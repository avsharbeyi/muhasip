pub mod archive;
pub mod bank;
pub mod encoding;
pub mod luca_accounts;
pub mod ubl_tr;
pub mod vergi_levhasi;

use muhasip_domain::{CompanyProfile, DocumentType, NormalizedDocument};
use thiserror::Error;

pub use archive::{unpack_zip_safely, ExtractedArchiveFile, ZipLimits};
pub use bank::{
    parse_bank_statement_csv, parse_bank_statement_excel, parse_bank_statement_mt940,
    BankTransaction, BankTxnDirection,
};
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

/// Validates whether a parsed document belongs to `company` based on document type and
/// extracted buyer/seller tax identifiers.
///
/// - For `DocumentType::UblInvoice`: if both `buyer_tax_id` and `seller_tax_id` are present
///   and neither matches `company.matches_tax_id`, returns `Err(ParserError::WrongCompanyVkn { .. })`.
/// - For non-invoice documents where buyer VKN is not printed (`OkcReceipt`, `SgkAccrual`,
///   `BankStatement`, `RentReceipt`, `TaxCertificate`, `Other`), a missing `buyer_tax_id`
///   returns `Ok(())` and never triggers `WrongCompanyVkn`.
pub fn validate_document_ownership(
    doc: &NormalizedDocument,
    buyer_tax_id: Option<&str>,
    seller_tax_id: Option<&str>,
    company: &CompanyProfile,
) -> Result<(), ParserError> {
    match doc.doc_type {
        DocumentType::UblInvoice => {
            if let (Some(buyer), Some(seller)) = (buyer_tax_id, seller_tax_id) {
                if !company.matches_tax_id(buyer) && !company.matches_tax_id(seller) {
                    let expected = match (&company.vkn, &company.tckn) {
                        (Some(v), Some(t)) => format!("{v}/{t}"),
                        (Some(v), None) => v.as_str().to_string(),
                        (None, Some(t)) => t.as_str().to_string(),
                        (None, None) => String::new(),
                    };
                    return Err(ParserError::WrongCompanyVkn {
                        expected,
                        found: format!("supplier={seller}, customer={buyer}"),
                    });
                }
            }
            Ok(())
        }
        DocumentType::OkcReceipt
        | DocumentType::SgkAccrual
        | DocumentType::BankStatement
        | DocumentType::RentReceipt
        | DocumentType::TaxCertificate
        | DocumentType::Other => Ok(()),
    }
}
