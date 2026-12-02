use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::rounding::round2;
use crate::voucher::{ApprovalStatus, JournalEntry};

/// Opening period debit/credit balance for a single TDHP account (Açılış Fişi / Devir).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpeningBalance {
    pub account_code: String,
    pub debit_try: Decimal,
    pub credit_try: Decimal,
}

/// Single account row in a cumulative Turkish Trial Balance (Mizan).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalanceRow {
    pub account_code: String,
    pub total_debit_try: Decimal,
    pub total_credit_try: Decimal,
    pub debit_balance_try: Decimal,
    pub credit_balance_try: Decimal,
}

/// Audit/control warning emitted during Trial Balance computation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalanceWarning {
    pub account_code: String,
    pub code: String,
    pub message: String,
}

/// Cumulative Trial Balance (Mizan) report across opening balances and approved/exported vouchers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalanceReport {
    pub rows: Vec<TrialBalanceRow>,
    pub grand_debit_try: Decimal,
    pub grand_credit_try: Decimal,
    pub is_balanced: bool,
    pub warnings: Vec<TrialBalanceWarning>,
}

fn is_cash_or_bank_account(account_code: &str) -> bool {
    account_code == "100"
        || account_code.starts_with("100.")
        || account_code == "102"
        || account_code.starts_with("102.")
}

/// Computes a cumulative Trial Balance (Mizan) by combining optional `OpeningBalance` rows
/// with all real (`is_memo_account == false`) lines of `Approved` and `Exported` journal entries.
///
/// Emits a `NegativeCashOrBankBalance` warning whenever any `100.*` (Kasa) or `102.*` (Bankalar)
/// account ends with a credit balance (`credit_balance_try > 0`).
pub fn compute_trial_balance(
    opening: &[OpeningBalance],
    entries: &[JournalEntry],
) -> TrialBalanceReport {
    let mut totals: BTreeMap<String, (Decimal, Decimal)> = BTreeMap::new();

    for ob in opening {
        let entry = totals
            .entry(ob.account_code.clone())
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        entry.0 += round2(ob.debit_try);
        entry.1 += round2(ob.credit_try);
    }

    for entry in entries {
        if !matches!(
            entry.approval_status,
            ApprovalStatus::Approved | ApprovalStatus::Exported
        ) {
            continue;
        }

        for line in &entry.lines {
            if line.is_memo_account {
                continue;
            }
            let acc = totals
                .entry(line.account_code.clone())
                .or_insert((Decimal::ZERO, Decimal::ZERO));
            acc.0 += round2(line.debit_try);
            acc.1 += round2(line.credit_try);
        }
    }

    let mut rows = Vec::with_capacity(totals.len());
    let mut warnings = Vec::new();
    let mut grand_debit_try = Decimal::ZERO;
    let mut grand_credit_try = Decimal::ZERO;

    for (account_code, (raw_debit, raw_credit)) in totals {
        let total_debit_try = round2(raw_debit);
        let total_credit_try = round2(raw_credit);

        let (debit_balance_try, credit_balance_try) = if total_debit_try >= total_credit_try {
            (round2(total_debit_try - total_credit_try), Decimal::ZERO)
        } else {
            (Decimal::ZERO, round2(total_credit_try - total_debit_try))
        };

        grand_debit_try += total_debit_try;
        grand_credit_try += total_credit_try;

        if is_cash_or_bank_account(&account_code) && credit_balance_try > Decimal::ZERO {
            warnings.push(TrialBalanceWarning {
                account_code: account_code.clone(),
                code: "NegativeCashOrBankBalance".to_owned(),
                message: format!(
                    "Account {account_code} ended with a credit balance of {credit_balance_try} TRY (negative cash/bank balance)"
                ),
            });
        }

        rows.push(TrialBalanceRow {
            account_code,
            total_debit_try,
            total_credit_try,
            debit_balance_try,
            credit_balance_try,
        });
    }

    grand_debit_try = round2(grand_debit_try);
    grand_credit_try = round2(grand_credit_try);
    let is_balanced = grand_debit_try == grand_credit_try;

    TrialBalanceReport {
        rows,
        grand_debit_try,
        grand_credit_try,
        is_balanced,
        warnings,
    }
}
