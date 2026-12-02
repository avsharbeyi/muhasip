use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::rounding::round2;
use crate::voucher::{verify_voucher_balance, ApprovalStatus, JournalEntry, JournalLine};
use crate::LedgerError;

/// TDHP account for foreign-exchange valuation gains (`646 Kambiyo Kârları`).
pub const FX_GAIN_ACCOUNT: &str = "646.01";

/// TDHP account for foreign-exchange valuation losses (`656 Kambiyo Zararları`).
pub const FX_LOSS_ACCOUNT: &str = "656.01";

/// Foreign-currency account balance position subject to period-end TCMB valuation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FxPosition {
    /// TDHP account code (e.g., `100.02`, `102.02`, `120.01`, `320.01`, `300.01`).
    pub account_code: String,
    /// ISO 4217 foreign currency code (e.g., `USD`, `EUR`, `GBP`).
    pub orig_currency: String,
    /// Open foreign-currency balance at period end.
    pub foreign_balance: Decimal,
    /// Current book value in TRY prior to valuation.
    pub book_value_try: Decimal,
    /// `true` for asset accounts (`100`/`102`/`120`); `false` for liability accounts (`300`/`320`).
    pub is_asset_side: bool,
}

/// Outcome direction of a period-end FX valuation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FxValuationDirection {
    Gain,
    Loss,
    Zero,
}

/// Result of a TCMB period-end FX valuation including the generated balanced TRY voucher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FxValuationResult {
    pub account_code: String,
    pub orig_currency: String,
    pub foreign_balance: Decimal,
    pub tcmb_period_end_rate: Decimal,
    pub book_value_try: Decimal,
    pub valued_try: Decimal,
    pub diff_try: Decimal,
    pub direction: FxValuationDirection,
    pub journal_entry: Option<JournalEntry>,
}

/// Performs TCMB period-end foreign-currency valuation (`646.01` / `656.01`) for a single
/// account position and produces a balanced TRY `JournalEntry` verified by `verify_voucher_balance`.
///
/// - Assets (`is_asset_side = true`, e.g. `100`/`102`/`120`):
///   - `diff > 0`: Dr `account_code`, Cr `646.01` (FX Gain)
///   - `diff < 0`: Dr `656.01`, Cr `account_code` (FX Loss)
/// - Liabilities (`is_asset_side = false`, e.g. `300`/`320`):
///   - `diff > 0`: Dr `656.01`, Cr `account_code` (FX Loss)
///   - `diff < 0`: Dr `account_code`, Cr `646.01` (FX Gain)
/// - `diff == 0`: returns `direction = Zero` and `journal_entry = None`.
pub fn build_fx_valuation_entry(
    position: &FxPosition,
    tcmb_period_end_rate: Decimal,
    valuation_date: NaiveDate,
) -> Result<FxValuationResult, LedgerError> {
    let account_code = position.account_code.trim();
    if account_code.is_empty() {
        return Err(LedgerError::EmptyVoucher);
    }
    if tcmb_period_end_rate <= Decimal::ZERO {
        return Err(LedgerError::MissingFxRate(position.orig_currency.clone()));
    }

    let valued_try = round2(position.foreign_balance * tcmb_period_end_rate);
    let book_value_try = round2(position.book_value_try);
    let diff_try = round2(valued_try - book_value_try);

    if diff_try == Decimal::ZERO {
        return Ok(FxValuationResult {
            account_code: account_code.to_owned(),
            orig_currency: position.orig_currency.clone(),
            foreign_balance: position.foreign_balance,
            tcmb_period_end_rate,
            book_value_try,
            valued_try,
            diff_try,
            direction: FxValuationDirection::Zero,
            journal_entry: None,
        });
    }

    let amount = diff_try.abs();
    let (debit_account, credit_account, direction) = match (position.is_asset_side, diff_try > Decimal::ZERO) {
        (true, true) => (account_code, FX_GAIN_ACCOUNT, FxValuationDirection::Gain),
        (true, false) => (FX_LOSS_ACCOUNT, account_code, FxValuationDirection::Loss),
        (false, true) => (FX_LOSS_ACCOUNT, account_code, FxValuationDirection::Loss),
        (false, false) => (account_code, FX_GAIN_ACCOUNT, FxValuationDirection::Gain),
    };

    let label = match direction {
        FxValuationDirection::Gain => "Kambiyo Kârı",
        FxValuationDirection::Loss => "Kambiyo Zararı",
        FxValuationDirection::Zero => unreachable!(),
    };
    let description = format!(
        "TCMB dönem sonu kur değerlemesi ({}) - {} {} @ {}",
        label, position.foreign_balance, position.orig_currency, tcmb_period_end_rate
    );

    let entry = JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: valuation_date,
        posting_date: valuation_date,
        entry_version: 1,
        approval_status: ApprovalStatus::Draft,
        description: description.clone(),
        lines: vec![
            JournalLine {
                account_code: debit_account.to_owned(),
                description: description.clone(),
                debit_try: amount,
                credit_try: Decimal::ZERO,
                orig_currency: Some(position.orig_currency.clone()),
                orig_amount: Some(position.foreign_balance),
                fx_rate: Some(tcmb_period_end_rate),
                is_memo_account: false,
            },
            JournalLine {
                account_code: credit_account.to_owned(),
                description,
                debit_try: Decimal::ZERO,
                credit_try: amount,
                orig_currency: Some(position.orig_currency.clone()),
                orig_amount: Some(position.foreign_balance),
                fx_rate: Some(tcmb_period_end_rate),
                is_memo_account: false,
            },
        ],
    };

    verify_voucher_balance(&entry)?;

    Ok(FxValuationResult {
        account_code: account_code.to_owned(),
        orig_currency: position.orig_currency.clone(),
        foreign_balance: position.foreign_balance,
        tcmb_period_end_rate,
        book_value_try,
        valued_try,
        diff_try,
        direction,
        journal_entry: Some(entry),
    })
}
