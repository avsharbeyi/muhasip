pub mod plans;
pub mod quota;

use thiserror::Error;

pub use plans::{PlanLimits, PlanTier};
pub use quota::{QuotaDecision, QuotaEnforcer, TenantUsage};

/// Errors produced by subscription plan parsing and quota enforcement.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BillingError {
    #[error("unknown plan tier: {0}")]
    UnknownPlanTier(String),

    #[error("quota exceeded for {resource}: {used} > {hard_limit}")]
    QuotaExceeded {
        resource: String,
        used: u32,
        hard_limit: u32,
    },
}
