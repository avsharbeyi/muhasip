pub mod corporate_tax;
pub mod engine;
pub mod memory;
pub mod nace;
pub mod phase3_analytics;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use corporate_tax::{
    calculate_corporate_tax, calculate_fgk, CorporateTaxInput, CorporateTaxResult, FgkInput,
    FgkResult, ASGARI_KV_RATE, DEFAULT_STANDARD_KV_RATE, EXPORT_DISCOUNT_POINTS, FGK_KKEG_RATE,
    MANUFACTURING_DISCOUNT_POINTS,
};
pub use engine::{AiClassificationPrompt, ClassifiedLine, RuleEngine, RuleOutcome};
pub use memory::{ClassificationMemoryRule, MemoryMatchScope, MemoryStore};
pub use nace::{NaceRule, NaceRuleSet};
pub use phase3_analytics::{
    analyze_financial_risks, analyze_sgk_incentives, simulate_passenger_car_purchase,
    simulate_sahis_vs_ltd, CarPurchaseOptionSummary, CarPurchaseSimulation,
    EntityComparisonSimulation, FinancialRiskAlert, FinancialRiskInput, FinancialRiskReport,
    SgkEmployeeInput, SgkIncentiveRecommendation, SgkIncentiveReport, ADAT_VAT_RATE,
    SGK_5510_MANUFACTURING_RATE, SGK_5510_NON_MANUFACTURING_RATE, SGK_6111_EMPLOYER_SHARE_RATE,
};

/// Errors produced by the Turkish accounting rule engine and memory store.
#[derive(Debug, Error)]
pub enum RuleError {
    #[error("mega-vendor VKN {0} requires an item pattern (VknAndItem); VknOnly is forbidden")]
    MegaVendorRequiresItemPattern(String),

    #[error("I/O error loading rule configuration: {0}")]
    Io(#[from] std::io::Error),

    #[error("failed to parse rule configuration: {0}")]
    Parse(String),
}

/// Tax deductibility and KKEG policy attached to an expense classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExpensePolicy {
    FullDeductible,
    PassengerCar7030,
    PassengerCarRentCap,
    Kkeg100,
}

/// Lowercases a string using Turkish casing rules (`I` -> `ı`, `İ` -> `i`).
pub(crate) fn turkish_lowercase(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            'I' => out.push('ı'),
            'İ' => out.push('i'),
            other => {
                for lc in other.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}
