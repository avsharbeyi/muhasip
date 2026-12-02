use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use muhasip_billing::{QuotaDecision, QuotaEnforcer};
use muhasip_domain::{
    BookType, CompanyAccount, CompanyProfile, EntityType, FleetType, KkegExpensePolicy, Tckn, Vkn,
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
