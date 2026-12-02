pub mod archive;
pub mod encoding;
pub mod luca_accounts;
pub mod ubl_tr;
pub mod vergi_levhasi;

use thiserror::Error;

pub use archive::{unpack_zip_safely, ExtractedArchiveFile, ZipLimits};
pub use encoding::decode_turkish_text;
pub use luca_accounts::parse_luca_account_plan_csv;
pub use ubl_tr::parse_ubl_tr_invoice;
pub use vergi_levhasi::{parse_vergi_levhasi_text, TaxCertificateData};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ParserError {
    #[error("invalid CSV input: {0}")]
    InvalidCsv(String),

    #[error("unsafe archive path: {0}")]
    UnsafeArchivePath(String),

    #[error("archive limit exceeded: {0}")]
    ArchiveLimitExceeded(String),

    #[error("corrupt archive: {0}")]
    ArchiveCorrupt(String),

    #[error("XML parse error: {0}")]
    XmlParse(String),

    #[error("wrong company VKN: expected {expected}, found {found}")]
    WrongCompanyVkn { expected: String, found: String },

    #[error("missing required field: {0}")]
    MissingField(String),
}
