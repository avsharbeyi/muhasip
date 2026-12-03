use std::str::FromStr;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use muhasip_billing::{PlanLimits, PlanTier, TenantUsage};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{hash_password, AuthContext, Role};
use crate::state::{
    ApiError, AppState, ApplicationStatus, MembershipApplication, TenantRecord, UserRecord,
};

/// Public-safe view of a membership application (never exposes `password_hash`).
#[derive(Debug, Clone, Serialize)]
pub struct ApplicationView {
    pub id: Uuid,
    pub tracking_code: String,
    pub office_name: String,
    pub contact_name: String,
    pub email: String,
    pub phone: String,
    pub tax_id: String,
    pub city: String,
    pub requested_plan: PlanTier,
    pub billing_cycle: String,
    pub estimated_companies: u32,
    pub notes: Option<String>,
    pub status: ApplicationStatus,
    pub quoted_amount_try: Decimal,
    pub payment_reference: Option<String>,
    pub payment_iban: Option<String>,
    pub payment_recipient: Option<String>,
    pub admin_note: Option<String>,
    pub activated_tenant_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

fn payment_bank_details() -> (String, String) {
    let iban = std::env::var("MERDIBAN_PAYMENT_IBAN")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "TR00 0000 0000 0000 0000 0000 00 (Onay sonrası iletilir)".to_string());
    let recipient = std::env::var("MERDIBAN_PAYMENT_RECIPIENT")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "MERDİBAN YAZILIM VE DANIŞMANLIK".to_string());
    (iban, recipient)
}

fn to_view(app: &MembershipApplication) -> ApplicationView {
    let (payment_iban, payment_recipient) =
        if app.status == ApplicationStatus::ApprovedAwaitingPayment {
            let (iban, recipient) = payment_bank_details();
            (Some(iban), Some(recipient))
        } else {
            (None, None)
        };

    ApplicationView {
        id: app.id,
        tracking_code: app.tracking_code.clone(),
        office_name: app.office_name.clone(),
        contact_name: app.contact_name.clone(),
        email: app.email.clone(),
        phone: app.phone.clone(),
        tax_id: app.tax_id.clone(),
        city: app.city.clone(),
        requested_plan: app.requested_plan,
        billing_cycle: app.billing_cycle.clone(),
        estimated_companies: app.estimated_companies,
        notes: app.notes.clone(),
        status: app.status,
        quoted_amount_try: app.quoted_amount_try,
        payment_reference: app.payment_reference.clone(),
        payment_iban,
        payment_recipient,
        admin_note: app.admin_note.clone(),
        activated_tenant_id: app.activated_tenant_id,
        created_at: app.created_at,
        updated_at: app.updated_at,
    }
}

#[derive(Debug, Deserialize)]
pub struct SubmitApplicationRequest {
    pub office_name: String,
    pub contact_name: String,
    pub email: String,
    pub phone: String,
    pub tax_id: String,
    pub city: String,
    pub requested_plan: String,
    pub billing_cycle: Option<String>,
    pub estimated_companies: Option<u32>,
    pub notes: Option<String>,
    pub password: String,
}

/// `POST /api/v1/public/applications`
///
/// Submits a new SMMM office membership application on `merdiban.com.tr`.
pub async fn submit_application(
    State(state): State<AppState>,
    Json(req): Json<SubmitApplicationRequest>,
) -> Result<(StatusCode, Json<ApplicationView>), ApiError> {
    let office_name = req.office_name.trim().to_string();
    let contact_name = req.contact_name.trim().to_string();
    let email = req.email.trim().to_ascii_lowercase();
    let phone = req.phone.trim().to_string();
    let tax_id = req.tax_id.trim().to_string();
    let city = req.city.trim().to_string();

    if office_name.is_empty() || contact_name.is_empty() || !email.contains('@') {
        return Err(ApiError::BadRequest(
            "ofis adı, yetkili adı ve geçerli e-posta zorunludur".to_string(),
        ));
    }
    if req.password.len() < 8 {
        return Err(ApiError::BadRequest(
            "şifre en az 8 karakter olmalıdır".to_string(),
        ));
    }

    let plan = PlanTier::from_str(&req.requested_plan)
        .map_err(|_| ApiError::BadRequest(format!("geçersiz paket: {}", req.requested_plan)))?;
    let billing_cycle = match req.billing_cycle.as_deref().map(str::trim) {
        Some("annual") | Some("yillik") => "annual".to_string(),
        _ => "monthly".to_string(),
    };

    let limits = PlanLimits::for_tier(plan);
    let quoted_amount_try = if billing_cycle == "annual" {
        // Annual prepay: 10 months price (2 months free)
        limits.monthly_price_try * Decimal::from(10)
    } else {
        limits.monthly_price_try
    };

    let password_hash = hash_password(&req.password);

    let mut store = state.store.write().expect("tenant store lock poisoned");
    if store.users_by_email.contains_key(&email) {
        return Err(ApiError::Conflict(
            "bu e-posta adresiyle zaten aktif bir Merdiban hesabı bulunuyor".to_string(),
        ));
    }
    let has_open_app = store.applications.values().any(|a| {
        a.email == email && a.status != ApplicationStatus::Rejected
    });
    if has_open_app {
        return Err(ApiError::Conflict(
            "bu e-posta adresi için devam eden bir başvuru zaten mevcut".to_string(),
        ));
    }

    let id = Uuid::new_v4();
    let short = id.simple().to_string()[..6].to_ascii_uppercase();
    let tracking_code = format!("MRD-{short}");
    let now = Utc::now();

    let app = MembershipApplication {
        id,
        tracking_code,
        office_name,
        contact_name,
        email,
        phone,
        tax_id,
        city,
        requested_plan: plan,
        billing_cycle,
        estimated_companies: req.estimated_companies.unwrap_or(limits.max_companies.min(30)),
        notes: req
            .notes
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty()),
        password_hash,
        status: ApplicationStatus::PendingReview,
        quoted_amount_try,
        payment_reference: None,
        admin_note: None,
        activated_tenant_id: None,
        created_at: now,
        updated_at: now,
    };

    let view = to_view(&app);
    store.applications.insert(id, app);
    Ok((StatusCode::CREATED, Json(view)))
}

/// `GET /api/v1/public/applications/{tracking_code}`
///
/// Allows an applicant to check their live approval & payment status via tracking code.
pub async fn get_application_status(
    State(state): State<AppState>,
    Path(tracking_code): Path<String>,
) -> Result<Json<ApplicationView>, ApiError> {
    let needle = tracking_code.trim().to_ascii_uppercase();
    let store = state.store.read().expect("tenant store lock poisoned");
    let app = store
        .applications
        .values()
        .find(|a| a.tracking_code.eq_ignore_ascii_case(&needle))
        .ok_or_else(|| ApiError::NotFound("başvuru takip kodu bulunamadı".to_string()))?;
    Ok(Json(to_view(app)))
}

fn require_platform_admin(auth: &AuthContext) -> Result<(), ApiError> {
    if !auth.role.is_platform_admin() {
        return Err(ApiError::Forbidden(
            "bu işlem yalnızca Merdiban Süper Admin (PlatformAdmin) yetkisiyle yapılabilir"
                .to_string(),
        ));
    }
    Ok(())
}

/// `GET /api/v1/admin/applications`
pub async fn list_applications_admin(
    auth: AuthContext,
    State(state): State<AppState>,
) -> Result<Json<Vec<ApplicationView>>, ApiError> {
    require_platform_admin(&auth)?;
    let store = state.store.read().expect("tenant store lock poisoned");
    let mut list: Vec<ApplicationView> = store.applications.values().map(to_view).collect();
    list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(Json(list))
}

#[derive(Debug, Deserialize)]
pub struct ApproveApplicationRequest {
    pub quoted_amount_try: Option<Decimal>,
    pub admin_note: Option<String>,
}

/// `POST /api/v1/admin/applications/{application_id}/approve`
///
/// Approves an application and moves it to `approved_awaiting_payment` with a payment reference.
pub async fn approve_application_admin(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(application_id): Path<Uuid>,
    Json(req): Json<ApproveApplicationRequest>,
) -> Result<Json<ApplicationView>, ApiError> {
    require_platform_admin(&auth)?;
    let mut store = state.store.write().expect("tenant store lock poisoned");
    let app = store
        .applications
        .get_mut(&application_id)
        .ok_or_else(|| ApiError::NotFound(format!("application {application_id} not found")))?;

    if app.status == ApplicationStatus::Active {
        return Err(ApiError::Conflict("başvuru zaten aktif edilmiş".to_string()));
    }

    if let Some(amount) = req.quoted_amount_try {
        if amount <= Decimal::ZERO {
            return Err(ApiError::BadRequest("tutar sıfırdan büyük olmalıdır".to_string()));
        }
        app.quoted_amount_try = amount;
    }
    app.admin_note = req
        .admin_note
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    app.status = ApplicationStatus::ApprovedAwaitingPayment;
    if app.payment_reference.is_none() {
        app.payment_reference = Some(format!("ODE-{}", app.tracking_code));
    }
    app.updated_at = Utc::now();

    let view = to_view(app);
    store.append_audit_log(
        auth.tenant_id,
        auth.user_id,
        "application.approved",
        application_id,
    );
    Ok(Json(view))
}

#[derive(Debug, Deserialize)]
pub struct RejectApplicationRequest {
    pub reason: Option<String>,
}

/// `POST /api/v1/admin/applications/{application_id}/reject`
pub async fn reject_application_admin(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(application_id): Path<Uuid>,
    Json(req): Json<RejectApplicationRequest>,
) -> Result<Json<ApplicationView>, ApiError> {
    require_platform_admin(&auth)?;
    let mut store = state.store.write().expect("tenant store lock poisoned");
    let app = store
        .applications
        .get_mut(&application_id)
        .ok_or_else(|| ApiError::NotFound(format!("application {application_id} not found")))?;

    if app.status == ApplicationStatus::Active {
        return Err(ApiError::Conflict("aktif edilmiş başvuru reddedilemez".to_string()));
    }

    app.status = ApplicationStatus::Rejected;
    app.admin_note = req
        .reason
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    app.updated_at = Utc::now();

    let view = to_view(app);
    store.append_audit_log(
        auth.tenant_id,
        auth.user_id,
        "application.rejected",
        application_id,
    );
    Ok(Json(view))
}

#[derive(Debug, Deserialize)]
pub struct ConfirmPaymentRequest {
    pub payment_note: Option<String>,
}

/// `POST /api/v1/admin/applications/{application_id}/confirm-payment`
///
/// Confirms payment, provisions an isolated `TenantRecord` + `OfficeOwner` `UserRecord`,
/// and activates the office so the applicant can sign in immediately.
pub async fn confirm_payment_admin(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(application_id): Path<Uuid>,
    Json(req): Json<ConfirmPaymentRequest>,
) -> Result<Json<ApplicationView>, ApiError> {
    require_platform_admin(&auth)?;
    let mut store = state.store.write().expect("tenant store lock poisoned");

    let app_snapshot = store
        .applications
        .get(&application_id)
        .cloned()
        .ok_or_else(|| ApiError::NotFound(format!("application {application_id} not found")))?;

    if app_snapshot.status == ApplicationStatus::Active {
        return Err(ApiError::Conflict("ödeme zaten onaylandı ve hesap aktif".to_string()));
    }
    if app_snapshot.status != ApplicationStatus::ApprovedAwaitingPayment {
        return Err(ApiError::Conflict(
            "ödeme onayından önce başvurunun onaylanmış olması gerekir".to_string(),
        ));
    }
    if store.users_by_email.contains_key(&app_snapshot.email) {
        return Err(ApiError::Conflict(
            "bu e-posta ile zaten aktif bir kullanıcı hesabı var".to_string(),
        ));
    }

    let new_tenant_id = Uuid::new_v4();
    let new_user_id = Uuid::new_v4();

    store.tenants.insert(
        new_tenant_id,
        TenantRecord {
            id: new_tenant_id,
            name: app_snapshot.office_name.clone(),
            plan_tier: app_snapshot.requested_plan,
            usage: TenantUsage {
                active_companies: 0,
                active_users: 1,
                monthly_ocr_used: 0,
                monthly_deterministic_docs: 0,
            },
            extra_ocr_credits: 0,
            suspended: false,
        },
    );

    store.users_by_email.insert(
        app_snapshot.email.clone(),
        UserRecord {
            id: new_user_id,
            tenant_id: new_tenant_id,
            email: app_snapshot.email.clone(),
            password_hash: app_snapshot.password_hash.clone(),
            role: Role::OfficeOwner,
        },
    );

    let app = store
        .applications
        .get_mut(&application_id)
        .expect("application verified above");
    app.status = ApplicationStatus::Active;
    app.activated_tenant_id = Some(new_tenant_id);
    if let Some(note) = req
        .payment_note
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        app.admin_note = Some(note);
    }
    app.updated_at = Utc::now();

    let view = to_view(app);
    store.append_audit_log(
        auth.tenant_id,
        auth.user_id,
        "application.payment_confirmed_and_activated",
        application_id,
    );
    Ok(Json(view))
}

/// Platform-level SMMM office summary (zero access to taxpayer books, invoices, or vouchers).
#[derive(Debug, Clone, Serialize)]
pub struct AdminTenantSummary {
    pub id: Uuid,
    pub name: String,
    pub owner_email: Option<String>,
    pub plan_tier: PlanTier,
    pub monthly_price_try: Decimal,
    pub max_companies: u32,
    pub active_companies: u32,
    pub active_users: u32,
    pub base_ocr_limit: u32,
    pub extra_ocr_credits: u32,
    pub effective_ocr_limit: u32,
    pub monthly_ocr_used: u32,
    pub suspended: bool,
}

fn build_tenant_summary(
    tenant: &TenantRecord,
    owner_email: Option<String>,
) -> AdminTenantSummary {
    let limits = PlanLimits::for_tier(tenant.plan_tier);
    let effective_ocr_limit = limits
        .monthly_ocr_limit
        .saturating_add(tenant.extra_ocr_credits);
    AdminTenantSummary {
        id: tenant.id,
        name: tenant.name.clone(),
        owner_email,
        plan_tier: tenant.plan_tier,
        monthly_price_try: limits.monthly_price_try,
        max_companies: limits.max_companies,
        active_companies: tenant.usage.active_companies,
        active_users: tenant.usage.active_users,
        base_ocr_limit: limits.monthly_ocr_limit,
        extra_ocr_credits: tenant.extra_ocr_credits,
        effective_ocr_limit,
        monthly_ocr_used: tenant.usage.monthly_ocr_used,
        suspended: tenant.suspended,
    }
}

/// `GET /api/v1/admin/tenants`
pub async fn list_tenants_admin(
    auth: AuthContext,
    State(state): State<AppState>,
) -> Result<Json<Vec<AdminTenantSummary>>, ApiError> {
    require_platform_admin(&auth)?;
    let platform_tenant_id = Uuid::from_u128(0x00000000_0000_4000_8000_000000000099);
    let store = state.store.read().expect("tenant store lock poisoned");

    let mut list: Vec<AdminTenantSummary> = store
        .tenants
        .values()
        .filter(|t| t.id != platform_tenant_id)
        .map(|t| {
            let owner_email = store
                .users_by_email
                .values()
                .find(|u| u.tenant_id == t.id && u.role == Role::OfficeOwner)
                .map(|u| u.email.clone());
            build_tenant_summary(t, owner_email)
        })
        .collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Json(list))
}

#[derive(Debug, Deserialize)]
pub struct UpdateTenantAdminRequest {
    pub plan_tier: Option<String>,
    pub add_ocr_credits: Option<i32>,
    pub extra_ocr_credits: Option<u32>,
    pub suspended: Option<bool>,
}

/// `PATCH /api/v1/admin/tenants/{tenant_id}`
///
/// Allows Merdiban PlatformAdmin to change an office's plan, grant/adjust OCR credits,
/// or suspend/reactivate the office account.
pub async fn update_tenant_admin(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(req): Json<UpdateTenantAdminRequest>,
) -> Result<Json<AdminTenantSummary>, ApiError> {
    require_platform_admin(&auth)?;
    let mut store = state.store.write().expect("tenant store lock poisoned");

    let new_tier = match req.plan_tier {
        Some(raw) => Some(
            PlanTier::from_str(&raw)
                .map_err(|_| ApiError::BadRequest(format!("geçersiz paket: {raw}")))?,
        ),
        None => None,
    };

    let owner_email = store
        .users_by_email
        .values()
        .find(|u| u.tenant_id == tenant_id && u.role == Role::OfficeOwner)
        .map(|u| u.email.clone());

    let tenant = store
        .tenants
        .get_mut(&tenant_id)
        .ok_or_else(|| ApiError::NotFound(format!("tenant {tenant_id} not found")))?;

    if let Some(tier) = new_tier {
        tenant.plan_tier = tier;
    }
    if let Some(set_credits) = req.extra_ocr_credits {
        tenant.extra_ocr_credits = set_credits;
    }
    if let Some(delta) = req.add_ocr_credits {
        if delta >= 0 {
            tenant.extra_ocr_credits = tenant.extra_ocr_credits.saturating_add(delta as u32);
        } else {
            tenant.extra_ocr_credits = tenant
                .extra_ocr_credits
                .saturating_sub(delta.unsigned_abs());
        }
    }
    if let Some(suspended) = req.suspended {
        tenant.suspended = suspended;
    }

    let summary = build_tenant_summary(tenant, owner_email);
    store.append_audit_log(
        auth.tenant_id,
        auth.user_id,
        "admin.tenant_updated",
        tenant_id,
    );
    Ok(Json(summary))
}
