use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use muhasip_billing::{QuotaDecision, QuotaEnforcer};
use muhasip_domain::{
    AccountSource, BookType, CompanyAccount, CompanyProfile, EntityType, FleetType,
    KkegExpensePolicy, Tckn, Vkn,
};
use muhasip_parsers::{parse_luca_account_plan_csv, parse_vergi_levhasi_text};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::AuthContext;
use crate::state::{ApiError, AppState, CompanyRecord};

#[derive(Debug, Deserialize)]
pub struct CreateFromVergiLevhasiRequest {
    pub text: String,
    pub book_type: Option<BookType>,
    pub entity_type: Option<EntityType>,
    pub fleet_type: Option<FleetType>,
    pub is_edefter_subject: Option<bool>,
    pub is_passenger_car_cap_exempt: Option<bool>,
    pub kkeg_policy: Option<KkegExpensePolicy>,
}

#[derive(Debug, Serialize)]
pub struct ImportLucaResponse {
    pub imported_count: usize,
    pub accounts: Vec<CompanyAccount>,
}

/// `POST /api/v1/companies/from-vergi-levhasi`
pub async fn create_from_vergi_levhasi(
    auth: AuthContext,
    State(state): State<AppState>,
    Json(req): Json<CreateFromVergiLevhasiRequest>,
) -> Result<(StatusCode, Json<CompanyRecord>), ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to create companies".to_string(),
        ));
    }

    let cert = parse_vergi_levhasi_text(&req.text)
        .map_err(|e| ApiError::BadRequest(format!("invalid Vergi Levhasi text: {e}")))?;

    let (vkn, tckn, default_entity_type) = match cert.vkn_or_tckn.len() {
        10 => {
            let parsed = Vkn::parse(&cert.vkn_or_tckn)
                .map_err(|e| ApiError::BadRequest(e.to_string()))?;
            (Some(parsed), None, EntityType::Ltd)
        }
        11 => {
            let parsed = Tckn::parse(&cert.vkn_or_tckn)
                .map_err(|e| ApiError::BadRequest(e.to_string()))?;
            (None, Some(parsed), EntityType::Sahis)
        }
        _ => {
            return Err(ApiError::BadRequest(format!(
                "invalid tax identifier length: {}",
                cert.vkn_or_tckn
            )));
        }
    };

    let profile = CompanyProfile {
        vkn,
        tckn,
        sgk_workplace_nos: Vec::new(),
        primary_nace: cert.primary_nace_code,
        secondary_naces: Vec::new(),
        book_type: req.book_type.unwrap_or(BookType::Bilanco),
        entity_type: req.entity_type.unwrap_or(default_entity_type),
        is_edefter_subject: req.is_edefter_subject.unwrap_or(false),
        fleet_type: req.fleet_type.unwrap_or(FleetType::None),
        is_passenger_car_cap_exempt: req.is_passenger_car_cap_exempt.unwrap_or(false),
        kkeg_policy: req.kkeg_policy.unwrap_or(KkegExpensePolicy::SubAccount770),
    };

    let mut store = state.store.write().expect("tenant store lock poisoned");
    let tenant = store
        .tenants
        .get_mut(&auth.tenant_id)
        .ok_or_else(|| ApiError::NotFound("tenant not found".to_string()))?;

    let limits = tenant.plan_tier.limits();
    if let QuotaDecision::Exceeded {
        resource,
        used,
        hard_limit,
    } = QuotaEnforcer::check_add_company(&limits, &tenant.usage)
    {
        return Err(ApiError::QuotaExceeded {
            resource,
            used,
            hard_limit,
        });
    }

    tenant.usage.active_companies = tenant.usage.active_companies.saturating_add(1);

    let company = CompanyRecord {
        id: Uuid::new_v4(),
        tenant_id: auth.tenant_id,
        title: cert.title,
        tax_office: cert.tax_office,
        tax_year: cert.tax_year,
        profile,
    };

    store.companies.insert(company.id, company.clone());

    Ok((StatusCode::CREATED, Json(company)))
}

/// `GET /api/v1/companies`
pub async fn list_companies(
    auth: AuthContext,
    State(state): State<AppState>,
) -> Result<Json<Vec<CompanyRecord>>, ApiError> {
    let store = state.store.read().expect("tenant store lock poisoned");
    let mut companies: Vec<CompanyRecord> = store
        .companies
        .values()
        .filter(|c| c.tenant_id == auth.tenant_id)
        .cloned()
        .collect();
    companies.sort_by(|a, b| a.title.cmp(&b.title).then_with(|| a.id.cmp(&b.id)));
    Ok(Json(companies))
}

/// `POST /api/v1/companies/{company_id}/accounts/import-luca`
pub async fn import_luca_accounts(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    body: Bytes,
) -> Result<Json<ImportLucaResponse>, ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to import accounts".to_string(),
        ));
    }

    {
        let store = state.store.read().expect("tenant store lock poisoned");
        let belongs_to_tenant = store
            .companies
            .get(&company_id)
            .is_some_and(|c| c.tenant_id == auth.tenant_id);
        if !belongs_to_tenant {
            return Err(ApiError::NotFound(format!(
                "company {company_id} not found"
            )));
        }
    }

    let accounts = parse_luca_account_plan_csv(&body)
        .map_err(|e| ApiError::BadRequest(format!("invalid Luca CSV: {e}")))?;

    let storage_key = format!(
        "tenants/{}/companies/{}/luca_accounts.csv",
        auth.tenant_id, company_id
    );
    state
        .storage
        .put_object(&storage_key, &body)
        .map_err(|e| ApiError::Internal(format!("failed to persist Luca CSV: {e}")))?;

    let imported_count = accounts.len();
    {
        let mut store = state.store.write().expect("tenant store lock poisoned");
        store
            .accounts
            .insert((auth.tenant_id, company_id), accounts.clone());
    }

    Ok(Json(ImportLucaResponse {
        imported_count,
        accounts,
    }))
}

/// `GET /api/v1/companies/{company_id}/accounts`
pub async fn list_company_accounts(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<Json<Vec<CompanyAccount>>, ApiError> {
    let store = state.store.read().expect("tenant store lock poisoned");
    let belongs_to_tenant = store
        .companies
        .get(&company_id)
        .is_some_and(|c| c.tenant_id == auth.tenant_id);
    if !belongs_to_tenant {
        return Err(ApiError::NotFound(format!(
            "company {company_id} not found"
        )));
    }

    let accounts = store
        .accounts
        .get(&(auth.tenant_id, company_id))
        .cloned()
        .unwrap_or_default();

    Ok(Json(accounts))
}

#[derive(Debug, Deserialize)]
pub struct UpdateCompanyRequest {
    pub title: Option<String>,
    pub tax_office: Option<String>,
    pub tax_year: Option<u16>,
    pub primary_nace: Option<String>,
    pub book_type: Option<BookType>,
    pub entity_type: Option<EntityType>,
    pub fleet_type: Option<FleetType>,
    pub is_edefter_subject: Option<bool>,
    pub is_passenger_car_cap_exempt: Option<bool>,
    pub kkeg_policy: Option<KkegExpensePolicy>,
}

/// `PATCH /api/v1/companies/{company_id}`
pub async fn update_company(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(req): Json<UpdateCompanyRequest>,
) -> Result<Json<CompanyRecord>, ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to update companies".to_string(),
        ));
    }

    let mut store = state.store.write().expect("tenant store lock poisoned");
    let company = store
        .companies
        .get_mut(&company_id)
        .filter(|c| c.tenant_id == auth.tenant_id)
        .ok_or_else(|| ApiError::NotFound(format!("company {company_id} not found")))?;

    if let Some(title) = req.title {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(ApiError::BadRequest("company title cannot be empty".to_string()));
        }
        company.title = trimmed.to_string();
    }
    if let Some(tax_office) = req.tax_office {
        let trimmed = tax_office.trim();
        if !trimmed.is_empty() {
            company.tax_office = trimmed.to_string();
        }
    }
    if let Some(tax_year) = req.tax_year {
        company.tax_year = Some(tax_year);
    }
    if let Some(primary_nace) = req.primary_nace {
        let trimmed = primary_nace.trim();
        if !trimmed.is_empty() {
            company.profile.primary_nace = trimmed.to_string();
        }
    }
    if let Some(book_type) = req.book_type {
        company.profile.book_type = book_type;
    }
    if let Some(entity_type) = req.entity_type {
        company.profile.entity_type = entity_type;
    }
    if let Some(fleet_type) = req.fleet_type {
        company.profile.fleet_type = fleet_type;
    }
    if let Some(is_edefter) = req.is_edefter_subject {
        company.profile.is_edefter_subject = is_edefter;
    }
    if let Some(is_exempt) = req.is_passenger_car_cap_exempt {
        company.profile.is_passenger_car_cap_exempt = is_exempt;
    }
    if let Some(kkeg_policy) = req.kkeg_policy {
        company.profile.kkeg_policy = kkeg_policy;
    }

    let updated = company.clone();
    store.append_audit_log(auth.tenant_id, auth.user_id, "company.updated", company_id);
    Ok(Json(updated))
}

/// `DELETE /api/v1/companies/{company_id}`
pub async fn delete_company(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to delete companies".to_string(),
        ));
    }

    let mut store = state.store.write().expect("tenant store lock poisoned");
    let belongs = store
        .companies
        .get(&company_id)
        .is_some_and(|c| c.tenant_id == auth.tenant_id);
    if !belongs {
        return Err(ApiError::NotFound(format!("company {company_id} not found")));
    }

    store.companies.remove(&company_id);
    let key = (auth.tenant_id, company_id);
    store.accounts.remove(&key);
    store.vouchers.remove(&key);
    store.single_entry_records.remove(&company_id);
    store.documents.remove(&key);
    store.memory_stores.remove(&key);
    store.vault_entries.remove(&key);

    if let Some(tenant) = store.tenants.get_mut(&auth.tenant_id) {
        tenant.usage.active_companies = tenant.usage.active_companies.saturating_sub(1);
    }
    store.append_audit_log(auth.tenant_id, auth.user_id, "company.deleted", company_id);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct UpsertCompanyAccountRequest {
    pub account_code: String,
    pub name: String,
    pub counterparty_vkn: Option<String>,
}

/// `POST /api/v1/companies/{company_id}/accounts`
pub async fn upsert_company_account(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(req): Json<UpsertCompanyAccountRequest>,
) -> Result<(StatusCode, Json<CompanyAccount>), ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to modify accounts".to_string(),
        ));
    }

    let code = req.account_code.trim().to_string();
    let name = req.name.trim().to_string();
    if code.len() < 3 || !code.chars().take(3).all(|c| c.is_ascii_digit()) {
        return Err(ApiError::BadRequest(
            "account_code must start with a 3-digit TDHP root code (e.g. 770.01)".to_string(),
        ));
    }
    if name.is_empty() {
        return Err(ApiError::BadRequest("account name cannot be empty".to_string()));
    }

    let root_code = code[..3].to_string();
    let account = CompanyAccount {
        root_code,
        account_code: code.clone(),
        name,
        counterparty_vkn: req
            .counterparty_vkn
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty()),
        source: AccountSource::LucaImport,
    };

    let mut store = state.store.write().expect("tenant store lock poisoned");
    let belongs = store
        .companies
        .get(&company_id)
        .is_some_and(|c| c.tenant_id == auth.tenant_id);
    if !belongs {
        return Err(ApiError::NotFound(format!("company {company_id} not found")));
    }

    let list = store.accounts.entry((auth.tenant_id, company_id)).or_default();
    if let Some(existing) = list.iter_mut().find(|a| a.account_code == code) {
        *existing = account.clone();
    } else {
        list.push(account.clone());
        list.sort_by(|a, b| a.account_code.cmp(&b.account_code));
    }

    Ok((StatusCode::CREATED, Json(account)))
}

/// `DELETE /api/v1/companies/{company_id}/accounts`
pub async fn clear_company_accounts(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to clear accounts".to_string(),
        ));
    }

    let mut store = state.store.write().expect("tenant store lock poisoned");
    let belongs = store
        .companies
        .get(&company_id)
        .is_some_and(|c| c.tenant_id == auth.tenant_id);
    if !belongs {
        return Err(ApiError::NotFound(format!("company {company_id} not found")));
    }

    store.accounts.remove(&(auth.tenant_id, company_id));
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /api/v1/companies/{company_id}/accounts/{account_code}`
pub async fn delete_company_account(
    auth: AuthContext,
    State(state): State<AppState>,
    Path((company_id, account_code)): Path<(Uuid, String)>,
) -> Result<StatusCode, ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to delete accounts".to_string(),
        ));
    }

    let mut store = state.store.write().expect("tenant store lock poisoned");
    let belongs = store
        .companies
        .get(&company_id)
        .is_some_and(|c| c.tenant_id == auth.tenant_id);
    if !belongs {
        return Err(ApiError::NotFound(format!("company {company_id} not found")));
    }

    let list = store
        .accounts
        .get_mut(&(auth.tenant_id, company_id))
        .ok_or_else(|| ApiError::NotFound(format!("account {account_code} not found")))?;

    let before = list.len();
    list.retain(|a| a.account_code != account_code);
    if list.len() == before {
        return Err(ApiError::NotFound(format!(
            "account {account_code} not found"
        )));
    }

    Ok(StatusCode::NO_CONTENT)
}
