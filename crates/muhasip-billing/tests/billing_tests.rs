use std::str::FromStr;

use muhasip_billing::{
    BillingError, PlanLimits, PlanTier, QuotaDecision, QuotaEnforcer, TenantUsage,
};
use rust_decimal::Decimal;

#[test]
fn plan_tier_limits_match_specification() {
    let ofis30 = PlanLimits::for_tier(PlanTier::Ofis30);
    assert_eq!(ofis30.tier, PlanTier::Ofis30);
    assert_eq!(ofis30.monthly_price_try, Decimal::new(12000, 0));
    assert_eq!(ofis30.max_companies, 30);
    assert_eq!(ofis30.max_users, 3);
    assert_eq!(ofis30.monthly_ocr_limit, 2500);
    assert_eq!(ofis30.ocr_grace_percent, 15);
    assert_eq!(ofis30.ocr_grace_limit(), 2875);

    let ofis75 = PlanLimits::for_tier(PlanTier::Ofis75);
    assert_eq!(ofis75.tier, PlanTier::Ofis75);
    assert_eq!(ofis75.monthly_price_try, Decimal::new(24000, 0));
    assert_eq!(ofis75.max_companies, 75);
    assert_eq!(ofis75.max_users, 6);
    assert_eq!(ofis75.monthly_ocr_limit, 7500);
    assert_eq!(ofis75.ocr_grace_percent, 15);
    assert_eq!(ofis75.ocr_grace_limit(), 8625);

    let ofis150 = PlanLimits::for_tier(PlanTier::Ofis150);
    assert_eq!(ofis150.tier, PlanTier::Ofis150);
    assert_eq!(ofis150.monthly_price_try, Decimal::new(42000, 0));
    assert_eq!(ofis150.max_companies, 150);
    assert_eq!(ofis150.max_users, 12);
    assert_eq!(ofis150.monthly_ocr_limit, 15000);
    assert_eq!(ofis150.ocr_grace_percent, 15);
    assert_eq!(ofis150.ocr_grace_limit(), 17250);

    let kurumsal = PlanLimits::for_tier(PlanTier::Kurumsal);
    assert_eq!(kurumsal.tier, PlanTier::Kurumsal);
    assert_eq!(kurumsal.monthly_price_try, Decimal::new(65000, 0));
    assert_eq!(kurumsal.max_companies, u32::MAX);
    assert_eq!(kurumsal.max_users, u32::MAX);
    assert_eq!(kurumsal.monthly_ocr_limit, u32::MAX);
    assert_eq!(kurumsal.ocr_grace_percent, 15);
}

#[test]
fn ofis30_ocr_quota_allows_up_to_2500_grace_up_to_2875_and_exceeds_at_2876() {
    let limits = PlanLimits::for_tier(PlanTier::Ofis30);

    // Exactly at 2500 -> Allowed
    let usage_at_limit = TenantUsage {
        monthly_ocr_used: 2499,
        ..Default::default()
    };
    assert_eq!(
        QuotaEnforcer::check_ocr_job(&limits, &usage_at_limit, 1),
        QuotaDecision::Allowed
    );

    // 2501 -> AllowedInGraceBuffer
    let usage_2500 = TenantUsage {
        monthly_ocr_used: 2500,
        ..Default::default()
    };
    assert_eq!(
        QuotaEnforcer::check_ocr_job(&limits, &usage_2500, 1),
        QuotaDecision::AllowedInGraceBuffer {
            used: 2501,
            limit: 2500,
            grace_limit: 2875,
        }
    );

    // 2875 (exact upper bound of 15% grace buffer) -> AllowedInGraceBuffer
    assert_eq!(
        QuotaEnforcer::check_ocr_job(&limits, &usage_2500, 375),
        QuotaDecision::AllowedInGraceBuffer {
            used: 2875,
            limit: 2500,
            grace_limit: 2875,
        }
    );

    // 2876 -> Exceeded
    assert_eq!(
        QuotaEnforcer::check_ocr_job(&limits, &usage_2500, 376),
        QuotaDecision::Exceeded {
            resource: "ocr_pages".to_string(),
            used: 2876,
            hard_limit: 2875,
        }
    );
}

#[test]
fn deterministic_xml_excel_docs_always_allowed_even_when_ocr_quota_exceeded() {
    let limits = PlanLimits::for_tier(PlanTier::Ofis30);
    let overloaded_usage = TenantUsage {
        active_companies: 30,
        active_users: 3,
        monthly_ocr_used: 5000,
        monthly_deterministic_docs: 100_000,
    };

    assert_eq!(
        QuotaEnforcer::check_deterministic_doc(&limits, &overloaded_usage),
        QuotaDecision::Allowed
    );
}

#[test]
fn company_and_user_caps_enforced_at_limit() {
    let limits = PlanLimits::for_tier(PlanTier::Ofis30);

    // 29 active companies -> 30th allowed
    let usage_29_companies = TenantUsage {
        active_companies: 29,
        ..Default::default()
    };
    assert_eq!(
        QuotaEnforcer::check_add_company(&limits, &usage_29_companies),
        QuotaDecision::Allowed
    );

    // 30 active companies -> 31st exceeded
    let usage_30_companies = TenantUsage {
        active_companies: 30,
        ..Default::default()
    };
    assert_eq!(
        QuotaEnforcer::check_add_company(&limits, &usage_30_companies),
        QuotaDecision::Exceeded {
            resource: "companies".to_string(),
            used: 31,
            hard_limit: 30,
        }
    );

    // 2 active users -> 3rd allowed
    let usage_2_users = TenantUsage {
        active_users: 2,
        ..Default::default()
    };
    assert_eq!(
        QuotaEnforcer::check_add_user(&limits, &usage_2_users),
        QuotaDecision::Allowed
    );

    // 3 active users -> 4th exceeded
    let usage_3_users = TenantUsage {
        active_users: 3,
        ..Default::default()
    };
    assert_eq!(
        QuotaEnforcer::check_add_user(&limits, &usage_3_users),
        QuotaDecision::Exceeded {
            resource: "users".to_string(),
            used: 4,
            hard_limit: 3,
        }
    );
}

#[test]
fn kurumsal_plan_handles_high_usage_without_integer_overflow() {
    let limits = PlanLimits::for_tier(PlanTier::Kurumsal);

    // Computing grace limit must not overflow u32::MAX
    assert_eq!(limits.ocr_grace_limit(), u32::MAX);

    let high_usage = TenantUsage {
        active_companies: 1_000_000,
        active_users: 50_000,
        monthly_ocr_used: u32::MAX - 10,
        monthly_deterministic_docs: 10_000_000,
    };

    assert_eq!(
        QuotaEnforcer::check_add_company(&limits, &high_usage),
        QuotaDecision::Allowed
    );
    assert_eq!(
        QuotaEnforcer::check_add_user(&limits, &high_usage),
        QuotaDecision::Allowed
    );
    assert_eq!(
        QuotaEnforcer::check_ocr_job(&limits, &high_usage, 10),
        QuotaDecision::Allowed
    );
    // Even if monthly_ocr_used + requested_pages exceeds u32::MAX, no panic occurs
    let decision = QuotaEnforcer::check_ocr_job(&limits, &high_usage, 100);
    assert!(matches!(decision, QuotaDecision::Exceeded { .. }));
}

#[test]
fn zero_page_ocr_job_within_limit_is_allowed_and_already_in_grace_stays_in_grace() {
    let limits = PlanLimits::for_tier(PlanTier::Ofis30);
    let usage_2500 = TenantUsage {
        monthly_ocr_used: 2500,
        ..Default::default()
    };
    assert_eq!(
        QuotaEnforcer::check_ocr_job(&limits, &usage_2500, 0),
        QuotaDecision::Allowed
    );

    let usage_2600 = TenantUsage {
        monthly_ocr_used: 2600,
        ..Default::default()
    };
    assert_eq!(
        QuotaEnforcer::check_ocr_job(&limits, &usage_2600, 0),
        QuotaDecision::AllowedInGraceBuffer {
            used: 2600,
            limit: 2500,
            grace_limit: 2875,
        }
    );
}

#[test]
fn plan_tier_parsing_and_quota_decision_into_result() {
    assert_eq!(PlanTier::from_str("ofis30"), Ok(PlanTier::Ofis30));
    assert_eq!(PlanTier::from_str("OFIS_75"), Ok(PlanTier::Ofis75));
    assert_eq!(PlanTier::from_str("ofis-150"), Ok(PlanTier::Ofis150));
    assert_eq!(PlanTier::from_str("Kurumsal"), Ok(PlanTier::Kurumsal));
    assert_eq!(
        PlanTier::from_str("unknown"),
        Err(BillingError::UnknownPlanTier("unknown".to_string()))
    );

    let limits: PlanLimits = PlanTier::Ofis30.into();
    assert_eq!(limits, PlanTier::Ofis30.limits());

    assert_eq!(QuotaDecision::Allowed.into_result(), Ok(()));
    assert_eq!(
        QuotaDecision::AllowedInGraceBuffer {
            used: 2501,
            limit: 2500,
            grace_limit: 2875,
        }
        .into_result(),
        Ok(())
    );
    assert_eq!(
        QuotaDecision::Exceeded {
            resource: "ocr_pages".to_string(),
            used: 2876,
            hard_limit: 2875,
        }
        .into_result(),
        Err(BillingError::QuotaExceeded {
            resource: "ocr_pages".to_string(),
            used: 2876,
            hard_limit: 2875,
        })
    );
}
