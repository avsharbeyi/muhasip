use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AccountSource {
    LucaImport,
    LucaDefaultTemplate,
    AutoAllocated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanyAccount {
    pub root_code: String,
    pub account_code: String,
    pub name: String,
    pub counterparty_vkn: Option<String>,
    pub source: AccountSource,
}
