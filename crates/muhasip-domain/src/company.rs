use serde::{Deserialize, Serialize};

use crate::tax_id::{Tckn, Vkn};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BookType {
    Bilanco,
    Isletme,
    SerbestMeslek,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntityType {
    Sahis,
    Ltd,
    As,
    DernekIktisadiIsletme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FleetType {
    None,
    PassengerOnly,
    CommercialOnly,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KkegExpensePolicy {
    SubAccount770,
    SubAccount689,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanyProfile {
    pub vkn: Option<Vkn>,
    pub tckn: Option<Tckn>,
    pub sgk_workplace_nos: Vec<String>,
    pub primary_nace: String,
    pub secondary_naces: Vec<String>,
    pub book_type: BookType,
    pub entity_type: EntityType,
    pub is_edefter_subject: bool,
    pub fleet_type: FleetType,
    pub is_passenger_car_cap_exempt: bool,
    pub kkeg_policy: KkegExpensePolicy,
}

impl CompanyProfile {
    /// Returns true if `id` matches either the company's VKN or its TCKN.
    pub fn matches_tax_id(&self, id: &str) -> bool {
        let trimmed = id.trim();
        self.vkn.as_ref().is_some_and(|v| v.as_str() == trimmed)
            || self.tckn.as_ref().is_some_and(|t| t.as_str() == trimmed)
    }
}
