pub mod account;
pub mod bank;
pub mod company;
pub mod document;
pub mod tax_id;

use thiserror::Error;

pub use account::{AccountSource, CompanyAccount};
pub use bank::{BankTransaction, BankTxnDirection};
pub use company::{BookType, CompanyProfile, EntityType, FleetType, KkegExpensePolicy};
pub use document::{
    DocumentDirection, DocumentType, InvoiceLifecycleStatus, NormalizedDocument, NormalizedLine,
    PaymentMethod,
};
pub use tax_id::{Tckn, Vkn};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("invalid Turkish VKN: {0}")]
    InvalidVkn(String),

    #[error("invalid Turkish TCKN: {0}")]
    InvalidTckn(String),
}
