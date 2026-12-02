pub mod depreciation;
pub mod rounding;
pub mod voucher;

use rust_decimal::Decimal;
use thiserror::Error;

pub use depreciation::{
    calculate_depreciation_schedule, AnnualDepreciationRow, FixedAssetInput, OtvKdvElection,
};
pub use rounding::{round2, split_ratio_try};
pub use voucher::{
    build_tdhp_voucher, verify_voucher_balance, ApprovalStatus, CounterpartyAccounts, JournalEntry,
    JournalLine,
};

/// Errors produced by TDHP voucher construction, balance verification, and depreciation calculation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum LedgerError {
    #[error("real journal lines are unbalanced: debit={debit}, credit={credit}")]
    UnbalancedRealLines { debit: Decimal, credit: Decimal },

    #[error("memo (950/951) journal lines are unbalanced: debit={debit}, credit={credit}")]
    UnbalancedMemoLines { debit: Decimal, credit: Decimal },

    #[error("voucher contains no lines")]
    EmptyVoucher,

    #[error("journal line cannot have negative amounts or both debit and credit populated")]
    NegativeOrBothSidesLine,

    #[error("missing or non-positive FX rate for non-TRY currency: {0}")]
    MissingFxRate(String),

    #[error("second-hand passenger car cannot elect ExpenseUpToCap for OTV/KDV")]
    SecondHandCannotExpenseOtvKdv,

    #[error("invalid fixed asset input: {0}")]
    InvalidAsset(String),
}
