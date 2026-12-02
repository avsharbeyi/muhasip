use serde::{Deserialize, Serialize};

use crate::{BillingError, PlanLimits};

/// Current resource consumption snapshot for a tenant office.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantUsage {
    pub active_companies: u32,
    pub active_users: u32,
    pub monthly_ocr_used: u32,
    pub monthly_deterministic_docs: u32,
}

/// Outcome of evaluating a tenant action against plan quotas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuotaDecision {
    Allowed,
    AllowedInGraceBuffer {
        used: u32,
        limit: u32,
        grace_limit: u32,
    },
    Exceeded {
        resource: String,
        used: u32,
        hard_limit: u32,
    },
}

impl QuotaDecision {
    /// Converts a [`QuotaDecision`] into a `Result`, failing only when [`QuotaDecision::Exceeded`].
    pub fn into_result(self) -> Result<(), BillingError> {
        match self {
            Self::Allowed | Self::AllowedInGraceBuffer { .. } => Ok(()),
            Self::Exceeded {
                resource,
                used,
                hard_limit,
            } => Err(BillingError::QuotaExceeded {
                resource,
                used,
                hard_limit,
            }),
        }
    }
}

/// Stateless evaluator enforcing subscription caps and the 15% OCR soft grace buffer.
pub struct QuotaEnforcer;

impl QuotaEnforcer {
    /// Checks whether adding one more taxpayer company stays within `max_companies`.
    pub fn check_add_company(limits: &PlanLimits, usage: &TenantUsage) -> QuotaDecision {
        check_count_cap("companies", usage.active_companies, limits.max_companies)
    }

    /// Checks whether adding one more office user stays within `max_users`.
    pub fn check_add_user(limits: &PlanLimits, usage: &TenantUsage) -> QuotaDecision {
        check_count_cap("users", usage.active_users, limits.max_users)
    }

    /// Checks whether an OCR job of `requested_pages` fits within the monthly limit or soft grace buffer.
    pub fn check_ocr_job(
        limits: &PlanLimits,
        usage: &TenantUsage,
        requested_pages: u32,
    ) -> QuotaDecision {
        let projected_u64 = u64::from(usage.monthly_ocr_used) + u64::from(requested_pages);
        let limit_u64 = u64::from(limits.monthly_ocr_limit);

        if projected_u64 <= limit_u64 {
            return QuotaDecision::Allowed;
        }

        let grace_limit = limits.ocr_grace_limit();
        let grace_limit_u64 = u64::from(grace_limit);
        let projected_u32 = projected_u64.min(u64::from(u32::MAX)) as u32;

        if projected_u64 <= grace_limit_u64 {
            QuotaDecision::AllowedInGraceBuffer {
                used: projected_u32,
                limit: limits.monthly_ocr_limit,
                grace_limit,
            }
        } else {
            QuotaDecision::Exceeded {
                resource: "ocr_pages".to_string(),
                used: projected_u32,
                hard_limit: grace_limit,
            }
        }
    }

    /// Layer 1 deterministic XML/Excel documents never consume OCR quota and are always allowed.
    pub fn check_deterministic_doc(_limits: &PlanLimits, _usage: &TenantUsage) -> QuotaDecision {
        QuotaDecision::Allowed
    }
}

fn check_count_cap(resource: &str, current: u32, hard_limit: u32) -> QuotaDecision {
    let projected = u64::from(current) + 1;
    if projected <= u64::from(hard_limit) {
        QuotaDecision::Allowed
    } else {
        QuotaDecision::Exceeded {
            resource: resource.to_string(),
            used: projected.min(u64::from(u32::MAX)) as u32,
            hard_limit,
        }
    }
}
