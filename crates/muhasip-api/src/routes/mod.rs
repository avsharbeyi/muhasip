pub mod applications;
pub mod companies;
pub mod documents;
pub mod exports;
pub mod internal_jobs;
pub mod phase2;
pub mod phase3;
pub mod vouchers;

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::Method;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use muhasip_billing::{PlanLimits, TenantUsage};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use uuid::Uuid;

use crate::auth::{verify_password, AuthContext, Role};
use crate::state::{ApiError, AppState};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    pub role: Role,
}

#[derive(Debug, Serialize)]
pub struct BillingStatusResponse {
    pub plan_limits: PlanLimits,
    pub usage: TenantUsage,
}

async fn health(State(state): State<AppState>) -> Json<Value> {
    if let Some(db) = &state.db {
        let db_status = match db.health_check().await {
            Ok(()) => "ok",
            Err(err) => {
                tracing::warn!("PostgreSQL health check failed: {err}");
                "error"
            }
        };
        let overall = if db_status == "ok" { "ok" } else { "degraded" };
        return Json(json!({
            "status": overall,
            "service": "muhasip-api",
            "db": db_status
        }));
    }

    Json(json!({
        "status": "ok",
        "service": "muhasip-api"
    }))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let email = req.email.trim().to_ascii_lowercase();
    let user = {
        let store = state.store.read().expect("tenant store lock poisoned");
        store.users_by_email.get(&email).cloned()
    }
    .ok_or_else(|| ApiError::Unauthorized("invalid email or password".to_string()))?;

    if !verify_password(&req.password, &user.password_hash) {
        return Err(ApiError::Unauthorized(
            "invalid email or password".to_string(),
        ));
    }

    {
        let store = state.store.read().expect("tenant store lock poisoned");
        if store
            .tenants
            .get(&user.tenant_id)
            .is_some_and(|t| t.suspended)
        {
            return Err(ApiError::Forbidden(
                "ofis hesabınız askıya alınmıştır; lütfen Merdiban yönetimi ile iletişime geçin"
                    .to_string(),
            ));
        }
    }

    let ctx = AuthContext {
        tenant_id: user.tenant_id,
        user_id: user.id,
        role: user.role,
    };
    let token = state.jwt.issue_token(&ctx)?;

    Ok(Json(LoginResponse {
        token,
        tenant_id: user.tenant_id,
        user_id: user.id,
        role: user.role,
    }))
}

async fn billing_status(
    auth: AuthContext,
    State(state): State<AppState>,
) -> Result<Json<BillingStatusResponse>, ApiError> {
    let store = state.store.read().expect("tenant store lock poisoned");
    let tenant = store
        .tenants
        .get(&auth.tenant_id)
        .ok_or_else(|| ApiError::NotFound("tenant not found".to_string()))?;

    let mut plan_limits = tenant.plan_tier.limits();
    plan_limits.monthly_ocr_limit = plan_limits
        .monthly_ocr_limit
        .saturating_add(tenant.extra_ocr_credits);

    Ok(Json(BillingStatusResponse {
        plan_limits,
        usage: tenant.usage.clone(),
    }))
}

async fn persist_on_mutation(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let is_mutation = matches!(
        *req.method(),
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );
    let response = next.run(req).await;
    if is_mutation && response.status().is_success() {
        if let Err(err) = state.persist_snapshot() {
            tracing::warn!("failed to persist local state snapshot: {err}");
        }
    }
    response
}

/// Builds the complete `muhasip-api` Axum router with CORS and tracing middleware.
pub fn build_router(state: AppState) -> Router {
    let persist_layer = middleware::from_fn_with_state(state.clone(), persist_on_mutation);
    let internal_routes = Router::new()
        .route("/internal/jobs/lease", post(internal_jobs::lease_job))
        .route(
            "/internal/jobs/{job_id}/blob",
            get(internal_jobs::download_job_blob),
        )
        .route(
            "/internal/jobs/{job_id}/complete",
            post(internal_jobs::complete_job),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            internal_jobs::require_worker_token,
        ));

    Router::new()
        .route("/health", get(health))
        .route(
            "/api/v1/public/applications",
            post(applications::submit_application),
        )
        .route(
            "/api/v1/public/applications/{tracking_code}",
            get(applications::get_application_status),
        )
        .route(
            "/api/v1/admin/applications",
            get(applications::list_applications_admin),
        )
        .route(
            "/api/v1/admin/applications/{application_id}/approve",
            post(applications::approve_application_admin),
        )
        .route(
            "/api/v1/admin/applications/{application_id}/reject",
            post(applications::reject_application_admin),
        )
        .route(
            "/api/v1/admin/applications/{application_id}/confirm-payment",
            post(applications::confirm_payment_admin),
        )
        .route(
            "/api/v1/admin/tenants",
            get(applications::list_tenants_admin),
        )
        .route(
            "/api/v1/admin/tenants/{tenant_id}",
            patch(applications::update_tenant_admin),
        )
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/billing/status", get(billing_status))
        .route(
            "/api/v1/companies/from-vergi-levhasi",
            post(companies::create_from_vergi_levhasi),
        )
        .route("/api/v1/companies", get(companies::list_companies))
        .route(
            "/api/v1/companies/{company_id}",
            patch(companies::update_company).delete(companies::delete_company),
        )
        .route(
            "/api/v1/companies/{company_id}/accounts/import-luca",
            post(companies::import_luca_accounts),
        )
        .route(
            "/api/v1/companies/{company_id}/accounts",
            get(companies::list_company_accounts)
                .post(companies::upsert_company_account)
                .delete(companies::clear_company_accounts),
        )
        .route(
            "/api/v1/companies/{company_id}/accounts/{account_code}",
            delete(companies::delete_company_account),
        )
        .route(
            "/api/v1/companies/{company_id}/documents/upload",
            post(documents::upload_document),
        )
        .route(
            "/api/v1/companies/{company_id}/vouchers",
            get(vouchers::list_vouchers),
        )
        .route(
            "/api/v1/companies/{company_id}/vouchers/{voucher_id}",
            delete(vouchers::delete_draft_voucher),
        )
        .route(
            "/api/v1/companies/{company_id}/single-entry",
            get(vouchers::list_single_entry),
        )
        .route(
            "/api/v1/companies/{company_id}/vouchers/{voucher_id}/approve",
            post(vouchers::approve_voucher),
        )
        .route(
            "/api/v1/companies/{company_id}/vouchers/{voucher_id}/reopen",
            post(vouchers::reopen_voucher),
        )
        .route(
            "/api/v1/companies/{company_id}/memory",
            post(vouchers::register_memory_rule),
        )
        .route(
            "/api/v1/companies/{company_id}/exports/luca",
            post(exports::export_luca),
        )
        .route(
            "/api/v1/companies/{company_id}/exports/gib-bdp",
            post(exports::export_gib_bdp),
        )
        .route(
            "/api/v1/companies/{company_id}/exports/luca-isletme",
            post(exports::export_luca_isletme),
        )
        .route(
            "/api/v1/companies/{company_id}/vault",
            get(phase2::list_vault_entries).post(phase2::create_vault_entry),
        )
        .route(
            "/api/v1/companies/{company_id}/vault/{entry_id}/reveal",
            post(phase2::reveal_vault_entry),
        )
        .route(
            "/api/v1/companies/{company_id}/e-notifications",
            get(phase2::list_e_notifications).post(phase2::create_e_notification),
        )
        .route(
            "/api/v1/companies/{company_id}/bank/import",
            post(phase2::import_bank_statement),
        )
        .route(
            "/api/v1/companies/{company_id}/trial-balance",
            get(phase2::get_trial_balance),
        )
        .route(
            "/api/v1/companies/{company_id}/tax/corporate-calc",
            post(phase2::calculate_corporate_tax_route),
        )
        .route(
            "/api/v1/companies/{company_id}/exports/kdv-iade",
            post(phase3::export_kdv_iade),
        )
        .route(
            "/api/v1/companies/{company_id}/analytics/sgk-incentives",
            post(phase3::analyze_sgk_incentives_route),
        )
        .route(
            "/api/v1/companies/{company_id}/analytics/risk-adat",
            post(phase3::analyze_risk_adat_route),
        )
        .route(
            "/api/v1/companies/{company_id}/analytics/tax-simulator",
            post(phase3::tax_simulator_route),
        )
        .route("/api/v1/audit-logs", get(vouchers::list_audit_logs))
        .merge(internal_routes)
        .layer(DefaultBodyLimit::max(50 * 1024 * 1024))
        .layer(persist_layer)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
