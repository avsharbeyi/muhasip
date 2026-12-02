use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{Duration, NaiveDate, Utc};
use muhasip_ledger::{
    build_daily_bank_vouchers, compute_trial_balance, TrialBalanceReport,
};
use muhasip_parsers::{
    parse_bank_statement_csv, parse_bank_statement_excel, parse_bank_statement_mt940,
};
use muhasip_rules::{
    calculate_corporate_tax, calculate_fgk, CorporateTaxInput, CorporateTaxResult, FgkInput,
    FgkResult, DEFAULT_STANDARD_KV_RATE,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{AuthContext, Role};
use crate::state::{
    ApiError, AppState, ENotificationRecord, ENotificationStatus, TenantStore, VaultEntryRecord,
};
use crate::vault::{decrypt_secret, encrypt_secret};

// ---------------------------------------------------------------------------
// Vault DTOs & Handlers
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CreateVaultEntryRequest {
    pub label: String,
    pub portal_type: String,
    pub username: String,
    pub secret: String,
    #[serde(default)]
    pub expires_at: Option<NaiveDate>,
}

/// Masked vault credential metadata returned by `GET /vault` and `POST /vault`.
/// Never contains plaintext or encrypted secret material.
#[derive(Debug, Serialize)]
pub struct VaultEntryView {
    pub id: Uuid,
    pub label: String,
    pub portal_type: String,
    pub username: String,
    pub expires_at: Option<NaiveDate>,
    pub expiry_status: String,
    pub days_remaining: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct RevealVaultEntryResponse {
    pub id: Uuid,
    pub secret: String,
}

fn require_vault_access(role: Role) -> Result<(), ApiError> {
    if matches!(role, Role::OfficeOwner | Role::Accountant) {
        Ok(())
    } else {
        Err(ApiError::Forbidden(
            "only OfficeOwner or Accountant may access the credential vault".to_string(),
        ))
    }
}

fn build_vault_view(entry: &VaultEntryRecord, today: NaiveDate) -> VaultEntryView {
    let (expiry_status, days_remaining) = match entry.expires_at {
        None => ("ok".to_string(), None),
        Some(exp) => {
            let days = (exp - today).num_days();
            let status = if days < 0 {
                "expired"
            } else if days <= 30 {
                "expiring_30d"
            } else {
                "ok"
            };
            (status.to_string(), Some(days))
        }
    };

    VaultEntryView {
        id: entry.id,
        label: entry.label.clone(),
        portal_type: entry.portal_type.clone(),
        username: entry.username.clone(),
        expires_at: entry.expires_at,
        expiry_status,
        days_remaining,
    }
}

/// `POST /api/v1/companies/{company_id}/vault`
pub async fn create_vault_entry(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(req): Json<CreateVaultEntryRequest>,
) -> Result<(StatusCode, Json<VaultEntryView>), ApiError> {
    require_vault_access(auth.role)?;

    if req.label.trim().is_empty()
        || req.portal_type.trim().is_empty()
        || req.username.trim().is_empty()
        || req.secret.is_empty()
    {
        return Err(ApiError::BadRequest(
            "label, portal_type, username, and secret are required".to_string(),
        ));
    }

    let entry_id = Uuid::new_v4();
    let encrypted_secret = encrypt_secret(&req.secret, auth.tenant_id, company_id, entry_id)
        .map_err(|e| ApiError::Internal(format!("vault encryption error: {e}")))?;

    let mut store = state.store.write().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let entry = VaultEntryRecord {
        id: entry_id,
        tenant_id: auth.tenant_id,
        company_id,
        label: req.label.trim().to_string(),
        portal_type: req.portal_type.trim().to_string(),
        username: req.username.trim().to_string(),
        encrypted_secret,
        expires_at: req.expires_at,
        created_at: Utc::now(),
    };

    let view = build_vault_view(&entry, Utc::now().date_naive());
    store
        .vault_entries
        .entry((auth.tenant_id, company_id))
        .or_default()
        .push(entry);
    store.append_audit_log(auth.tenant_id, auth.user_id, "vault.created", entry_id);

    Ok((StatusCode::CREATED, Json(view)))
}

/// `GET /api/v1/companies/{company_id}/vault`
pub async fn list_vault_entries(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<Json<Vec<VaultEntryView>>, ApiError> {
    require_vault_access(auth.role)?;

    let store = state.store.read().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let today = Utc::now().date_naive();
    let views = store
        .vault_entries
        .get(&(auth.tenant_id, company_id))
        .map(|entries| entries.iter().map(|e| build_vault_view(e, today)).collect())
        .unwrap_or_default();

    Ok(Json(views))
}

/// `POST /api/v1/companies/{company_id}/vault/{entry_id}/reveal`
pub async fn reveal_vault_entry(
    auth: AuthContext,
    State(state): State<AppState>,
    Path((company_id, entry_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<RevealVaultEntryResponse>, ApiError> {
    require_vault_access(auth.role)?;

    let mut store = state.store.write().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let encrypted = store
        .vault_entries
        .get(&(auth.tenant_id, company_id))
        .and_then(|entries| entries.iter().find(|e| e.id == entry_id))
        .map(|e| e.encrypted_secret.clone())
        .ok_or_else(|| ApiError::NotFound(format!("vault entry {entry_id} not found")))?;

    let secret = decrypt_secret(&encrypted, auth.tenant_id, company_id, entry_id)
        .map_err(|e| ApiError::Internal(format!("vault decryption error: {e}")))?;

    store.append_audit_log(auth.tenant_id, auth.user_id, "vault.revealed", entry_id);

    Ok(Json(RevealVaultEntryResponse {
        id: entry_id,
        secret,
    }))
}

// ---------------------------------------------------------------------------
// E-Tebligat Statutory Tracker DTOs & Handlers
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CreateENotificationRequest {
    pub sender: String,
    pub subject: String,
    #[serde(default)]
    pub reference_no: Option<String>,
    pub sent_date: NaiveDate,
    #[serde(default)]
    pub status: ENotificationStatus,
}

/// `POST /api/v1/companies/{company_id}/e-notifications`
///
/// Automatically computes Turkish statutory deadlines under VUK md. 107/A:
/// - `deemed_served_date = sent_date + 5 days`
/// - `objection_deadline = deemed_served_date + 30 days`
pub async fn create_e_notification(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(req): Json<CreateENotificationRequest>,
) -> Result<(StatusCode, Json<ENotificationRecord>), ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to create e-notifications".to_string(),
        ));
    }

    if req.sender.trim().is_empty() || req.subject.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "sender and subject are required".to_string(),
        ));
    }

    let deemed_served_date = req.sent_date + Duration::days(5);
    let objection_deadline = deemed_served_date + Duration::days(30);

    let mut store = state.store.write().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let record = ENotificationRecord {
        id: Uuid::new_v4(),
        tenant_id: auth.tenant_id,
        company_id,
        sender: req.sender.trim().to_string(),
        subject: req.subject.trim().to_string(),
        reference_no: req
            .reference_no
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        sent_date: req.sent_date,
        deemed_served_date,
        objection_deadline,
        status: req.status,
        created_at: Utc::now(),
    };

    store
        .e_notifications
        .entry((auth.tenant_id, company_id))
        .or_default()
        .push(record.clone());

    Ok((StatusCode::CREATED, Json(record)))
}

/// `GET /api/v1/companies/{company_id}/e-notifications`
pub async fn list_e_notifications(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<Json<Vec<ENotificationRecord>>, ApiError> {
    let store = state.store.read().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let items = store
        .e_notifications
        .get(&(auth.tenant_id, company_id))
        .cloned()
        .unwrap_or_default();

    Ok(Json(items))
}

// ---------------------------------------------------------------------------
// Bank Statement Import Handler
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct BankImportResponse {
    pub transactions_parsed: usize,
    pub vouchers_created: usize,
}

/// `POST /api/v1/companies/{company_id}/bank/import`
///
/// Accepts raw CSV / MT940 / XLS / XLSX bank statement bytes with headers:
/// - `X-Filename` (default `"statement.csv"`)
/// - `X-Bank-Account` (default `"102.01"`)
pub async fn import_bank_statement(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<BankImportResponse>), ApiError> {
    if !auth.role.can_upload_documents() {
        return Err(ApiError::Forbidden(
            "role is not permitted to import bank statements".to_string(),
        ));
    }

    if body.is_empty() {
        return Err(ApiError::BadRequest(
            "bank statement body cannot be empty".to_string(),
        ));
    }

    let filename = headers
        .get("x-filename")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("statement.csv");

    let bank_account = headers
        .get("x-bank-account")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("102.01");

    let lower_name = filename.to_ascii_lowercase();
    let txns = if lower_name.ends_with(".sta")
        || lower_name.ends_with(".mt940")
        || lower_name.ends_with(".940")
    {
        parse_bank_statement_mt940(&body)
    } else if lower_name.ends_with(".xls") || lower_name.ends_with(".xlsx") {
        parse_bank_statement_excel(&body)
    } else {
        parse_bank_statement_csv(&body)
    }
    .map_err(|e| ApiError::BadRequest(format!("failed to parse bank statement: {e}")))?;

    let key = (auth.tenant_id, company_id);
    let company_accounts = {
        let store = state.store.read().expect("tenant store lock poisoned");
        ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;
        store.accounts.get(&key).cloned().unwrap_or_default()
    };

    let vouchers = build_daily_bank_vouchers(bank_account, &txns, &company_accounts)
        .map_err(|e| ApiError::BadRequest(format!("failed to build daily bank vouchers: {e}")))?;

    let transactions_parsed = txns.len();
    let vouchers_created = vouchers.len();

    {
        let mut store = state.store.write().expect("tenant store lock poisoned");
        ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;
        store.vouchers.entry(key).or_default().extend(vouchers);
    }

    Ok((
        StatusCode::CREATED,
        Json(BankImportResponse {
            transactions_parsed,
            vouchers_created,
        }),
    ))
}

// ---------------------------------------------------------------------------
// Cumulative Trial Balance (Mizan) Handler
// ---------------------------------------------------------------------------

/// `GET /api/v1/companies/{company_id}/trial-balance`
pub async fn get_trial_balance(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<Json<TrialBalanceReport>, ApiError> {
    let store = state.store.read().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let key = (auth.tenant_id, company_id);
    let opening = store
        .opening_balances
        .get(&key)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let vouchers = store
        .vouchers
        .get(&key)
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    let report = compute_trial_balance(opening, vouchers);
    Ok(Json(report))
}

// ---------------------------------------------------------------------------
// Corporate Tax (FGK 10% KKEG + Yurt İçi Asgari KV 10% + Export/Mfg Discount)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CorporateTaxCalcRequest {
    #[serde(default)]
    pub equity_try: Decimal,
    #[serde(default)]
    pub foreign_liabilities_try: Decimal,
    #[serde(default)]
    pub total_financing_expenses_try: Decimal,
    pub commercial_profit_try: Decimal,
    #[serde(default)]
    pub kkeg_try: Decimal,
    #[serde(default)]
    pub exemptions_and_deductions_try: Decimal,
    #[serde(default)]
    pub prior_year_losses_try: Decimal,
    #[serde(default)]
    pub asgari_kv_exempt_deductions_try: Decimal,
    #[serde(default)]
    pub export_profit_try: Decimal,
    #[serde(default)]
    pub manufacturing_profit_try: Decimal,
    #[serde(default)]
    pub standard_rate: Option<Decimal>,
}

#[derive(Debug, Serialize)]
pub struct CorporateTaxCalcResponse {
    pub fgk: FgkResult,
    pub total_kkeg_try: Decimal,
    pub corporate_tax: CorporateTaxResult,
}

/// `POST /api/v1/companies/{company_id}/tax/corporate-calc`
pub async fn calculate_corporate_tax_route(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(req): Json<CorporateTaxCalcRequest>,
) -> Result<Json<CorporateTaxCalcResponse>, ApiError> {
    {
        let store = state.store.read().expect("tenant store lock poisoned");
        ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;
    }

    let fgk = calculate_fgk(&FgkInput {
        equity_try: req.equity_try,
        foreign_liabilities_try: req.foreign_liabilities_try,
        total_financing_expenses_try: req.total_financing_expenses_try,
    });

    let total_kkeg_try = req.kkeg_try + fgk.fgk_kkeg_try;

    let corporate_tax = calculate_corporate_tax(&CorporateTaxInput {
        commercial_profit_try: req.commercial_profit_try,
        kkeg_try: total_kkeg_try,
        exemptions_and_deductions_try: req.exemptions_and_deductions_try,
        prior_year_losses_try: req.prior_year_losses_try,
        asgari_kv_exempt_deductions_try: req.asgari_kv_exempt_deductions_try,
        export_profit_try: req.export_profit_try,
        manufacturing_profit_try: req.manufacturing_profit_try,
        standard_rate: req.standard_rate.unwrap_or(DEFAULT_STANDARD_KV_RATE),
    });

    Ok(Json(CorporateTaxCalcResponse {
        fgk,
        total_kkeg_try,
        corporate_tax,
    }))
}

fn ensure_company_in_tenant(
    store: &TenantStore,
    tenant_id: Uuid,
    company_id: Uuid,
) -> Result<(), ApiError> {
    let owned = store
        .companies
        .get(&company_id)
        .is_some_and(|c| c.tenant_id == tenant_id);
    if !owned {
        return Err(ApiError::NotFound(format!(
            "company {company_id} not found"
        )));
    }
    Ok(())
}
