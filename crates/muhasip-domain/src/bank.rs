use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Cash-flow direction of a bank statement transaction from the company's perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BankTxnDirection {
    /// Money entering the bank account (TDHP Dr 102.xx).
    Inflow,
    /// Money leaving the bank account (TDHP Cr 102.xx).
    Outflow,
}

/// Normalized single bank statement transaction parsed from CSV, MT940, XLS, or XLSX.
///
/// `amount_try` is always positive (`> 0`) in TRY; `direction` carries inflow/outflow sign.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BankTransaction {
    pub txn_date: NaiveDate,
    pub description: String,
    pub amount_try: Decimal,
    pub direction: BankTxnDirection,
    pub counterparty_vkn: Option<String>,
    pub reference: Option<String>,
}
