use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocumentType {
    UblInvoice,
    OkcReceipt,
    RentReceipt,
    SgkAccrual,
    TaxCertificate,
    BankStatement,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocumentDirection {
    Purchase,
    Sale,
    PurchaseReturn,
    SaleReturn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InvoiceLifecycleStatus {
    Active,
    Cancelled,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PaymentMethod {
    OpenAccount,
    Cash,
    CompanyCard,
    PartnerAccount,
    Bank,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedLine {
    pub line_no: u32,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub line_extension_amount: Decimal,
    pub vat_rate: Decimal,
    pub vat_amount: Decimal,
    pub tevkifat_ratio: Option<(u8, u8)>,
    pub tevkifat_amount: Decimal,
    pub otv_amount: Decimal,
    pub is_passenger_car_related: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedDocument {
    pub id: Uuid,
    pub ettn: Option<String>,
    pub doc_no: Option<String>,
    pub doc_type: DocumentType,
    pub document_date: NaiveDate,
    pub direction: DocumentDirection,
    pub lifecycle_status: InvoiceLifecycleStatus,
    pub payment_method: PaymentMethod,
    pub currency: String,
    pub fx_rate: Option<Decimal>,
    pub counterparty_vkn: Option<String>,
    pub counterparty_name: Option<String>,
    pub lines: Vec<NormalizedLine>,
    pub total_payable: Decimal,
}
