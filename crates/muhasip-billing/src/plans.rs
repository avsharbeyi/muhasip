use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::BillingError;

/// Subscription tiers for Merdiban SMMM accounting offices (100 OCR docs / company / month).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlanTier {
    Ofis30,
    Ofis50,
    Ofis75,
    Ofis100,
    Ofis150,
    Kurumsal,
}

impl PlanTier {
    /// Returns the canonical quota and pricing configuration for this plan tier.
    pub fn limits(self) -> PlanLimits {
        PlanLimits::for_tier(self)
    }
}

impl FromStr for PlanTier {
    type Err = BillingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "ofis30" | "ofis_30" | "ofis-30" | "merdiban30" | "30" => Ok(Self::Ofis30),
            "ofis50" | "ofis_50" | "ofis-50" | "merdiban50" | "50" => Ok(Self::Ofis50),
            "ofis75" | "ofis_75" | "ofis-75" | "merdiban75" | "75" => Ok(Self::Ofis75),
            "ofis100" | "ofis_100" | "ofis-100" | "merdiban100" | "100" => Ok(Self::Ofis100),
            "ofis150" | "ofis_150" | "ofis-150" | "merdiban150" | "150" => Ok(Self::Ofis150),
            "kurumsal" | "150+" | "ozel" | "merdiban150+" => Ok(Self::Kurumsal),
            _ => Err(BillingError::UnknownPlanTier(s.to_string())),
        }
    }
}

/// Pricing and hard/soft resource limits associated with a subscription plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanLimits {
    pub tier: PlanTier,
    pub monthly_price_try: Decimal,
    pub max_companies: u32,
    pub max_users: u32,
    pub monthly_ocr_limit: u32,
    pub ocr_grace_percent: u8,
}

impl PlanLimits {
    const DEFAULT_OCR_GRACE_PERCENT: u8 = 15;

    /// Builds the standard [`PlanLimits`] configuration for the given [`PlanTier`].
    pub fn for_tier(tier: PlanTier) -> Self {
        match tier {
            PlanTier::Ofis30 => Self {
                tier,
                monthly_price_try: Decimal::new(5_000, 0),
                max_companies: 30,
                max_users: 3,
                monthly_ocr_limit: 3_000,
                ocr_grace_percent: Self::DEFAULT_OCR_GRACE_PERCENT,
            },
            PlanTier::Ofis50 => Self {
                tier,
                monthly_price_try: Decimal::new(7_500, 0),
                max_companies: 50,
                max_users: 5,
                monthly_ocr_limit: 5_000,
                ocr_grace_percent: Self::DEFAULT_OCR_GRACE_PERCENT,
            },
            PlanTier::Ofis75 => Self {
                tier,
                monthly_price_try: Decimal::new(10_500, 0),
                max_companies: 75,
                max_users: 7,
                monthly_ocr_limit: 7_500,
                ocr_grace_percent: Self::DEFAULT_OCR_GRACE_PERCENT,
            },
            PlanTier::Ofis100 => Self {
                tier,
                monthly_price_try: Decimal::new(13_000, 0),
                max_companies: 100,
                max_users: 10,
                monthly_ocr_limit: 10_000,
                ocr_grace_percent: Self::DEFAULT_OCR_GRACE_PERCENT,
            },
            PlanTier::Ofis150 => Self {
                tier,
                monthly_price_try: Decimal::new(18_000, 0),
                max_companies: 150,
                max_users: 15,
                monthly_ocr_limit: 15_000,
                ocr_grace_percent: Self::DEFAULT_OCR_GRACE_PERCENT,
            },
            PlanTier::Kurumsal => Self {
                tier,
                monthly_price_try: Decimal::new(22_000, 0),
                max_companies: u32::MAX,
                max_users: u32::MAX,
                monthly_ocr_limit: u32::MAX,
                ocr_grace_percent: Self::DEFAULT_OCR_GRACE_PERCENT,
            },
        }
    }

    /// Computes the upper bound of the OCR soft grace buffer using exact integer ceiling arithmetic.
    pub fn ocr_grace_limit(&self) -> u32 {
        let limit = u64::from(self.monthly_ocr_limit);
        let grace_pct = u64::from(self.ocr_grace_percent);
        let grace_extra = (limit * grace_pct + 99) / 100;
        limit.saturating_add(grace_extra).min(u64::from(u32::MAX)) as u32
    }
}

impl From<PlanTier> for PlanLimits {
    fn from(tier: PlanTier) -> Self {
        Self::for_tier(tier)
    }
}
