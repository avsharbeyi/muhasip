use chrono::NaiveDate;
use muhasip_domain::{
    CompanyProfile, DocumentDirection, KkegExpensePolicy, NormalizedDocument, PaymentMethod,
};
use muhasip_rules::ClassifiedLine;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::rounding::{round2, split_ratio_try};
use crate::LedgerError;

/// Workflow approval state for a generated TDHP journal voucher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ApprovalStatus {
    Draft,
    Approved,
    Exported,
}

/// Single debit or credit line within a Turkish TDHP journal voucher.
///
/// Per VUK md. 215, official balances are strictly in TRY (`debit_try`, `credit_try`)
/// with optional original foreign-currency memo columns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalLine {
    pub account_code: String,
    pub description: String,
    pub debit_try: Decimal,
    pub credit_try: Decimal,
    pub orig_currency: Option<String>,
    pub orig_amount: Option<Decimal>,
    pub fx_rate: Option<Decimal>,
    pub is_memo_account: bool,
}

/// Balanced TDHP journal voucher (muhasebe fişi) linked to a source document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: Uuid,
    pub document_id: Uuid,
    pub document_date: NaiveDate,
    pub posting_date: NaiveDate,
    pub entry_version: u32,
    pub approval_status: ApprovalStatus,
    pub description: String,
    pub lines: Vec<JournalLine>,
}

/// Luca-compatible TDHP counterparty, VAT, and 950/951 memo account mappings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterpartyAccounts {
    pub receivable_account: String,
    pub payable_account: String,
    pub cash_account: String,
    pub card_account: String,
    pub partner_account: String,
    pub bank_account: String,
    pub vat_deductible_prefix: String,
    pub vat2_pending_account: String,
    pub vat_payable_prefix: String,
    pub vat2_payable_account: String,
    pub memo_kkeg_debit: String,
    pub memo_kkeg_credit: String,
}

impl Default for CounterpartyAccounts {
    fn default() -> Self {
        Self {
            receivable_account: "120.01".to_string(),
            payable_account: "320.01".to_string(),
            cash_account: "100.01".to_string(),
            card_account: "309.01".to_string(),
            partner_account: "331.01".to_string(),
            bank_account: "102.01".to_string(),
            vat_deductible_prefix: "191".to_string(),
            vat2_pending_account: "191.90".to_string(),
            vat_payable_prefix: "391".to_string(),
            vat2_payable_account: "360.01".to_string(),
            memo_kkeg_debit: "950.01".to_string(),
            memo_kkeg_credit: "951.01".to_string(),
        }
    }
}

/// Verifies strict double-entry balance separately for real (`is_memo_account = false`)
/// and memo (`is_memo_account = true`, `950`/`951`) lines.
///
/// An unbalanced memo line can never mask an unbalanced real entry.
pub fn verify_voucher_balance(entry: &JournalEntry) -> Result<(), LedgerError> {
    if entry.lines.is_empty() {
        return Err(LedgerError::EmptyVoucher);
    }

    let mut real_debit = Decimal::ZERO;
    let mut real_credit = Decimal::ZERO;
    let mut memo_debit = Decimal::ZERO;
    let mut memo_credit = Decimal::ZERO;

    for line in &entry.lines {
        if line.debit_try < Decimal::ZERO
            || line.credit_try < Decimal::ZERO
            || (line.debit_try > Decimal::ZERO && line.credit_try > Decimal::ZERO)
        {
            return Err(LedgerError::NegativeOrBothSidesLine);
        }

        if line.is_memo_account {
            memo_debit += line.debit_try;
            memo_credit += line.credit_try;
        } else {
            real_debit += line.debit_try;
            real_credit += line.credit_try;
        }
    }

    if real_debit != real_credit || real_debit <= Decimal::ZERO {
        return Err(LedgerError::UnbalancedRealLines {
            debit: real_debit,
            credit: real_credit,
        });
    }

    if memo_debit != memo_credit {
        return Err(LedgerError::UnbalancedMemoLines {
            debit: memo_debit,
            credit: memo_credit,
        });
    }

    Ok(())
}

/// Builds a TRY-balanced Turkish TDHP journal voucher from a normalized document
/// and its classified lines, then verifies balance before returning.
pub fn build_tdhp_voucher(
    doc: &NormalizedDocument,
    lines: &[ClassifiedLine],
    company: &CompanyProfile,
    posting_date: NaiveDate,
    accounts: &CounterpartyAccounts,
) -> Result<JournalEntry, LedgerError> {
    if lines.is_empty() {
        return Err(LedgerError::EmptyVoucher);
    }

    let fx_ctx = FxContext::from_document(doc)?;
    let mut journal_lines = Vec::new();

    match doc.direction {
        DocumentDirection::Purchase | DocumentDirection::SaleReturn => {
            let mut real_debits = Decimal::ZERO;
            let mut other_real_credits = Decimal::ZERO;

            for line in lines {
                let base_try = fx_ctx.to_try(line.line_extension_amount);
                let vat_try = fx_ctx.to_try(line.vat_amount);
                let tevkifat_try = fx_ctx.to_try(line.tevkifat_amount);

                let kkeg_account = resolve_kkeg_account(line, company);
                let (base_ded, base_kkeg) = split_ratio_try(base_try, line.deductible_ratio);

                if base_ded > Decimal::ZERO {
                    journal_lines.push(fx_ctx.debit_line(
                        line.target_account.clone(),
                        line.description.clone(),
                        base_ded,
                        false,
                    ));
                    real_debits += base_ded;
                }

                if base_kkeg > Decimal::ZERO {
                    journal_lines.push(fx_ctx.debit_line(
                        kkeg_account.clone(),
                        format!("{} (KKEG)", line.description),
                        base_kkeg,
                        false,
                    ));
                    real_debits += base_kkeg;
                }

                let mut total_kkeg = base_kkeg;

                if vat_try > Decimal::ZERO {
                    let vat_account = format_vat_account(&accounts.vat_deductible_prefix, line.vat_rate);

                    if tevkifat_try > Decimal::ZERO {
                        let vendor_vat = (vat_try - tevkifat_try).max(Decimal::ZERO);
                        let (vendor_vat_ded, vendor_vat_kkeg) =
                            split_ratio_try(vendor_vat, line.deductible_ratio);

                        if vendor_vat_ded > Decimal::ZERO {
                            journal_lines.push(fx_ctx.debit_line(
                                vat_account,
                                format!("{} - İndirilecek KDV", line.description),
                                vendor_vat_ded,
                                false,
                            ));
                            real_debits += vendor_vat_ded;
                        }

                        if vendor_vat_kkeg > Decimal::ZERO {
                            journal_lines.push(fx_ctx.debit_line(
                                kkeg_account.clone(),
                                format!("{} - KKEG KDV", line.description),
                                vendor_vat_kkeg,
                                false,
                            ));
                            real_debits += vendor_vat_kkeg;
                            total_kkeg += vendor_vat_kkeg;
                        }

                        // 7491 Sayılı Kanun: Withheld KDV-2 booked to payment-conditioned 191.90 Dr / 360.01 Cr
                        if line.vat2_pending_payment && tevkifat_try > Decimal::ZERO {
                            journal_lines.push(fx_ctx.debit_line(
                                accounts.vat2_pending_account.clone(),
                                format!("{} - Ödeme Şartlı KDV-2", line.description),
                                tevkifat_try,
                                false,
                            ));
                            real_debits += tevkifat_try;

                            journal_lines.push(fx_ctx.credit_line(
                                accounts.vat2_payable_account.clone(),
                                format!("{} - Ödenecek KDV-2 Tevkifat", line.description),
                                tevkifat_try,
                                false,
                            ));
                            other_real_credits += tevkifat_try;
                        }
                    } else {
                        let (vat_ded, vat_kkeg) = split_ratio_try(vat_try, line.deductible_ratio);

                        if vat_ded > Decimal::ZERO {
                            journal_lines.push(fx_ctx.debit_line(
                                vat_account,
                                format!("{} - İndirilecek KDV", line.description),
                                vat_ded,
                                false,
                            ));
                            real_debits += vat_ded;
                        }

                        if vat_kkeg > Decimal::ZERO {
                            journal_lines.push(fx_ctx.debit_line(
                                kkeg_account.clone(),
                                format!("{} - KKEG KDV", line.description),
                                vat_kkeg,
                                false,
                            ));
                            real_debits += vat_kkeg;
                            total_kkeg += vat_kkeg;
                        }
                    }
                }

                if line.emit_memo_950_951 && total_kkeg > Decimal::ZERO {
                    journal_lines.push(JournalLine {
                        account_code: accounts.memo_kkeg_debit.clone(),
                        description: format!("{} - KKEG Nazım Borç", line.description),
                        debit_try: total_kkeg,
                        credit_try: Decimal::ZERO,
                        orig_currency: None,
                        orig_amount: None,
                        fx_rate: None,
                        is_memo_account: true,
                    });
                    journal_lines.push(JournalLine {
                        account_code: accounts.memo_kkeg_credit.clone(),
                        description: format!("{} - KKEG Nazım Alacak", line.description),
                        debit_try: Decimal::ZERO,
                        credit_try: total_kkeg,
                        orig_currency: None,
                        orig_amount: None,
                        fx_rate: None,
                        is_memo_account: true,
                    });
                }
            }

            let balancing_credit = real_debits - other_real_credits;
            if balancing_credit > Decimal::ZERO {
                let cp_account = counterparty_account_for_payment(
                    doc.direction,
                    doc.payment_method,
                    accounts,
                );
                journal_lines.push(fx_ctx.credit_line(
                    cp_account.to_string(),
                    counterparty_description(doc),
                    balancing_credit,
                    false,
                ));
            }
        }
        DocumentDirection::Sale | DocumentDirection::PurchaseReturn => {
            let mut real_credits = Decimal::ZERO;

            for line in lines {
                let base_try = fx_ctx.to_try(line.line_extension_amount);
                let vat_try = fx_ctx.to_try(line.vat_amount);
                let tevkifat_try = fx_ctx.to_try(line.tevkifat_amount);

                if base_try > Decimal::ZERO {
                    journal_lines.push(fx_ctx.credit_line(
                        line.target_account.clone(),
                        line.description.clone(),
                        base_try,
                        false,
                    ));
                    real_credits += base_try;
                }

                let net_vat_payable = (vat_try - tevkifat_try).max(Decimal::ZERO);
                if net_vat_payable > Decimal::ZERO {
                    let vat_account = format_vat_account(&accounts.vat_payable_prefix, line.vat_rate);
                    journal_lines.push(fx_ctx.credit_line(
                        vat_account,
                        format!("{} - Hesaplanan KDV", line.description),
                        net_vat_payable,
                        false,
                    ));
                    real_credits += net_vat_payable;
                }
            }

            if real_credits > Decimal::ZERO {
                let cp_account = counterparty_account_for_payment(
                    doc.direction,
                    doc.payment_method,
                    accounts,
                );
                journal_lines.insert(
                    0,
                    fx_ctx.debit_line(
                        cp_account.to_string(),
                        counterparty_description(doc),
                        real_credits,
                        false,
                    ),
                );
            }
        }
    }

    let entry = JournalEntry {
        id: Uuid::new_v4(),
        document_id: doc.id,
        document_date: doc.document_date,
        posting_date,
        entry_version: 1,
        approval_status: ApprovalStatus::Draft,
        description: build_entry_description(doc),
        lines: journal_lines,
    };

    verify_voucher_balance(&entry)?;
    Ok(entry)
}

struct FxContext {
    currency: Option<String>,
    rate: Option<Decimal>,
}

impl FxContext {
    fn from_document(doc: &NormalizedDocument) -> Result<Self, LedgerError> {
        if doc.currency.eq_ignore_ascii_case("TRY") {
            return Ok(Self {
                currency: None,
                rate: None,
            });
        }

        match doc.fx_rate {
            Some(rate) if rate > Decimal::ZERO => Ok(Self {
                currency: Some(doc.currency.clone()),
                rate: Some(rate),
            }),
            _ => Err(LedgerError::MissingFxRate(doc.currency.clone())),
        }
    }

    fn to_try(&self, amount: Decimal) -> Decimal {
        match self.rate {
            Some(rate) => round2(amount * rate),
            None => round2(amount),
        }
    }

    fn orig_amount_for_try(&self, amount_try: Decimal) -> Option<Decimal> {
        self.rate.map(|rate| round2(amount_try / rate))
    }

    fn debit_line(
        &self,
        account_code: String,
        description: String,
        debit_try: Decimal,
        is_memo_account: bool,
    ) -> JournalLine {
        JournalLine {
            account_code,
            description,
            debit_try,
            credit_try: Decimal::ZERO,
            orig_currency: self.currency.clone(),
            orig_amount: self.orig_amount_for_try(debit_try),
            fx_rate: self.rate,
            is_memo_account,
        }
    }

    fn credit_line(
        &self,
        account_code: String,
        description: String,
        credit_try: Decimal,
        is_memo_account: bool,
    ) -> JournalLine {
        JournalLine {
            account_code,
            description,
            debit_try: Decimal::ZERO,
            credit_try,
            orig_currency: self.currency.clone(),
            orig_amount: self.orig_amount_for_try(credit_try),
            fx_rate: self.rate,
            is_memo_account,
        }
    }
}

fn resolve_kkeg_account(line: &ClassifiedLine, company: &CompanyProfile) -> String {
    line.kkeg_account.clone().unwrap_or_else(|| match company.kkeg_policy {
        KkegExpensePolicy::SubAccount770 => "770.99".to_string(),
        KkegExpensePolicy::SubAccount689 => "689.01".to_string(),
    })
}

fn format_vat_account(prefix: &str, vat_rate: Decimal) -> String {
    let pct = if vat_rate <= Decimal::ONE {
        vat_rate * Decimal::from(100)
    } else {
        vat_rate
    };
    let rate_int: u32 = pct.round_dp(0).try_into().unwrap_or(0);
    format!("{prefix}.{rate_int:02}")
}

fn counterparty_account_for_payment<'a>(
    direction: DocumentDirection,
    payment_method: PaymentMethod,
    accounts: &'a CounterpartyAccounts,
) -> &'a str {
    match payment_method {
        PaymentMethod::OpenAccount => match direction {
            DocumentDirection::Purchase | DocumentDirection::PurchaseReturn => {
                &accounts.payable_account
            }
            DocumentDirection::Sale | DocumentDirection::SaleReturn => &accounts.receivable_account,
        },
        PaymentMethod::Cash => &accounts.cash_account,
        PaymentMethod::CompanyCard => &accounts.card_account,
        PaymentMethod::PartnerAccount => &accounts.partner_account,
        PaymentMethod::Bank => &accounts.bank_account,
    }
}

fn counterparty_description(doc: &NormalizedDocument) -> String {
    match (&doc.counterparty_name, &doc.doc_no) {
        (Some(name), Some(doc_no)) => format!("{name} ({doc_no})"),
        (Some(name), None) => name.clone(),
        (None, Some(doc_no)) => format!("Fatura {doc_no}"),
        (None, None) => "Cari Hesap".to_string(),
    }
}

fn build_entry_description(doc: &NormalizedDocument) -> String {
    match (&doc.doc_no, &doc.counterparty_name) {
        (Some(doc_no), Some(name)) => format!("{doc_no} - {name}"),
        (Some(doc_no), None) => doc_no.clone(),
        (None, Some(name)) => name.clone(),
        (None, None) => "TDHP Mahsup Fişi".to_string(),
    }
}
