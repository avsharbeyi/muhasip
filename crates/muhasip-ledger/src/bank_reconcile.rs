use std::collections::BTreeMap;

use chrono::NaiveDate;
use muhasip_domain::{BankTransaction, BankTxnDirection, CompanyAccount};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::rounding::round2;
use crate::voucher::{verify_voucher_balance, ApprovalStatus, JournalEntry, JournalLine};
use crate::LedgerError;

fn normalize_tr_keyword(input: &str) -> String {
    input
        .chars()
        .filter(|c| *c != '\u{307}')
        .map(|c| match c {
            'İ' | 'I' | 'ı' | 'i' => 'i',
            'Ü' | 'ü' => 'u',
            'Ö' | 'ö' => 'o',
            'Ş' | 'ş' => 's',
            'Ç' | 'ç' => 'c',
            'Ğ' | 'ğ' => 'g',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

fn has_word(normalized: &str, word: &str) -> bool {
    normalized
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| token == word)
}

fn find_counterparty_account(
    vkn: Option<&str>,
    root: &str,
    company_accounts: &[CompanyAccount],
) -> Option<String> {
    let target_vkn = vkn.map(str::trim).filter(|v| !v.is_empty())?;
    let prefix = format!("{root}.");
    company_accounts
        .iter()
        .find(|acc| {
            acc.counterparty_vkn.as_deref() == Some(target_vkn)
                && (acc.root_code == root || acc.account_code.starts_with(&prefix))
        })
        .map(|acc| acc.account_code.clone())
}

fn classify_counterpart_account(
    txn: &BankTransaction,
    company_accounts: &[CompanyAccount],
) -> String {
    let norm = normalize_tr_keyword(&txn.description);

    match txn.direction {
        BankTxnDirection::Inflow => {
            if has_word(&norm, "pos") || norm.contains("uye isyeri") {
                return "108.01".to_owned();
            }
            if let Some(code) =
                find_counterparty_account(txn.counterparty_vkn.as_deref(), "120", company_accounts)
            {
                return code;
            }
            "120.01".to_owned()
        }
        BankTxnDirection::Outflow => {
            if norm.contains("komisyon")
                || norm.contains("eft ucreti")
                || norm.contains("eft masrafi")
                || norm.contains("havale masrafi")
                || has_word(&norm, "faiz")
            {
                return "780.01".to_owned();
            }
            if norm.contains("vergi")
                || has_word(&norm, "gib")
                || has_word(&norm, "kdv")
                || norm.contains("stopaj")
            {
                return "360.01".to_owned();
            }
            if has_word(&norm, "sgk") || has_word(&norm, "prim") {
                return "361.01".to_owned();
            }
            if let Some(code) =
                find_counterparty_account(txn.counterparty_vkn.as_deref(), "320", company_accounts)
            {
                return code;
            }
            "320.01".to_owned()
        }
    }
}

/// Groups bank statement transactions by `(bank_account_code, txn_date)` into **one balanced
/// TRY `JournalEntry` per bank account per day** per Turkish e-Defter daily bank voucher rules.
///
/// Automatically routes counterpart lines (`108.01` POS, `780.01` bank fees/interest,
/// `360.01` tax/GİB/KDV/stopaj, `361.01` SGK/prim, matched `120.xx`/`320.xx` by VKN,
/// or fallback `120.01`/`320.01`) and verifies balance on every generated voucher.
pub fn build_daily_bank_vouchers(
    bank_account_code: &str,
    txns: &[BankTransaction],
    company_accounts: &[CompanyAccount],
) -> Result<Vec<JournalEntry>, LedgerError> {
    let bank_code = bank_account_code.trim();
    if bank_code.is_empty() {
        return Err(LedgerError::EmptyVoucher);
    }
    if txns.is_empty() {
        return Ok(Vec::new());
    }

    let mut grouped: BTreeMap<NaiveDate, Vec<&BankTransaction>> = BTreeMap::new();
    for txn in txns {
        grouped.entry(txn.txn_date).or_default().push(txn);
    }

    let mut vouchers = Vec::with_capacity(grouped.len());
    for (txn_date, day_txns) in grouped {
        let mut lines = Vec::with_capacity(day_txns.len() * 2);

        for txn in day_txns {
            let amount = round2(txn.amount_try);
            if amount <= Decimal::ZERO {
                return Err(LedgerError::NegativeOrBothSidesLine);
            }

            let counterpart_code = classify_counterpart_account(txn, company_accounts);
            let line_desc = match &txn.reference {
                Some(r) if !r.trim().is_empty() => format!("{} [{}]", txn.description, r.trim()),
                _ => txn.description.clone(),
            };

            match txn.direction {
                BankTxnDirection::Inflow => {
                    lines.push(JournalLine {
                        account_code: bank_code.to_owned(),
                        description: line_desc.clone(),
                        debit_try: amount,
                        credit_try: Decimal::ZERO,
                        orig_currency: None,
                        orig_amount: None,
                        fx_rate: None,
                        is_memo_account: false,
                    });
                    lines.push(JournalLine {
                        account_code: counterpart_code,
                        description: line_desc,
                        debit_try: Decimal::ZERO,
                        credit_try: amount,
                        orig_currency: None,
                        orig_amount: None,
                        fx_rate: None,
                        is_memo_account: false,
                    });
                }
                BankTxnDirection::Outflow => {
                    lines.push(JournalLine {
                        account_code: counterpart_code,
                        description: line_desc.clone(),
                        debit_try: amount,
                        credit_try: Decimal::ZERO,
                        orig_currency: None,
                        orig_amount: None,
                        fx_rate: None,
                        is_memo_account: false,
                    });
                    lines.push(JournalLine {
                        account_code: bank_code.to_owned(),
                        description: line_desc,
                        debit_try: Decimal::ZERO,
                        credit_try: amount,
                        orig_currency: None,
                        orig_amount: None,
                        fx_rate: None,
                        is_memo_account: false,
                    });
                }
            }
        }

        let entry = JournalEntry {
            id: Uuid::new_v4(),
            document_id: Uuid::new_v4(),
            document_date: txn_date,
            posting_date: txn_date,
            entry_version: 1,
            approval_status: ApprovalStatus::Draft,
            description: format!("Günlük Banka Fişi - {bank_code} - {txn_date}"),
            lines,
        };

        verify_voucher_balance(&entry)?;
        vouchers.push(entry);
    }

    Ok(vouchers)
}
