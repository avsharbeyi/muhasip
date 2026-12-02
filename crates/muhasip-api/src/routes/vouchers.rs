use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use muhasip_ledger::{
    summarize_single_entry_period, verify_voucher_balance, ApprovalStatus, JournalEntry,
    SingleEntryPeriodSummary, SingleEntryRecord,
};
use muhasip_rules::{ClassificationMemoryRule, MemoryStore};
use serde::Serialize;
use uuid::Uuid;

use crate::auth::{AuthContext, Role};
use crate::state::{default_mega_vendor_vkns, ApiError, AppState, AuditLogEntry};

#[derive(Debug, Serialize)]
pub struct SingleEntryListResponse {
    pub records: Vec<SingleEntryRecord>,
    pub summary: SingleEntryPeriodSummary,
}

/// `GET /api/v1/companies/{company_id}/vouchers`
pub async fn list_vouchers(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<Json<Vec<JournalEntry>>, ApiError> {
    let store = state.store.read().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let vouchers = store
        .vouchers
        .get(&(auth.tenant_id, company_id))
        .cloned()
        .unwrap_or_default();

    Ok(Json(vouchers))
}

/// `GET /api/v1/companies/{company_id}/single-entry`
pub async fn list_single_entry(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<Json<SingleEntryListResponse>, ApiError> {
    let store = state.store.read().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let records = store
        .single_entry_records
        .get(&company_id)
        .cloned()
        .unwrap_or_default();
    let summary = summarize_single_entry_period(&records);

    Ok(Json(SingleEntryListResponse { records, summary }))
}

/// `POST /api/v1/companies/{company_id}/vouchers/{voucher_id}/approve`
pub async fn approve_voucher(
    auth: AuthContext,
    State(state): State<AppState>,
    Path((company_id, voucher_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<JournalEntry>, ApiError> {
    if !auth.role.can_smmm_approve_or_export() {
        return Err(ApiError::Forbidden(
            "only OfficeOwner or Accountant may approve vouchers".to_string(),
        ));
    }

    let mut store = state.store.write().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let updated = {
        let vouchers = store
            .vouchers
            .get_mut(&(auth.tenant_id, company_id))
            .ok_or_else(|| ApiError::NotFound(format!("voucher {voucher_id} not found")))?;

        let voucher = vouchers
            .iter_mut()
            .find(|v| v.id == voucher_id)
            .ok_or_else(|| ApiError::NotFound(format!("voucher {voucher_id} not found")))?;

        if voucher.approval_status == ApprovalStatus::Exported {
            return Err(ApiError::Conflict(
                "already exported; reopen first".to_string(),
            ));
        }

        verify_voucher_balance(voucher)
            .map_err(|e| ApiError::BadRequest(format!("voucher balance check failed: {e}")))?;

        voucher.approval_status = ApprovalStatus::Approved;
        voucher.clone()
    };

    store.append_audit_log(auth.tenant_id, auth.user_id, "voucher.approved", voucher_id);

    Ok(Json(updated))
}

/// `POST /api/v1/companies/{company_id}/vouchers/{voucher_id}/reopen`
pub async fn reopen_voucher(
    auth: AuthContext,
    State(state): State<AppState>,
    Path((company_id, voucher_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<JournalEntry>, ApiError> {
    if !auth.role.can_smmm_approve_or_export() {
        return Err(ApiError::Forbidden(
            "only OfficeOwner or Accountant may reopen vouchers".to_string(),
        ));
    }

    let mut store = state.store.write().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let updated = {
        let vouchers = store
            .vouchers
            .get_mut(&(auth.tenant_id, company_id))
            .ok_or_else(|| ApiError::NotFound(format!("voucher {voucher_id} not found")))?;

        let voucher = vouchers
            .iter_mut()
            .find(|v| v.id == voucher_id)
            .ok_or_else(|| ApiError::NotFound(format!("voucher {voucher_id} not found")))?;

        match voucher.approval_status {
            ApprovalStatus::Approved | ApprovalStatus::Exported => {
                voucher.approval_status = ApprovalStatus::Draft;
                voucher.entry_version = voucher.entry_version.saturating_add(1);
                voucher.clone()
            }
            ApprovalStatus::Draft => {
                return Err(ApiError::Conflict(
                    "voucher is already in Draft status".to_string(),
                ));
            }
        }
    };

    store.append_audit_log(auth.tenant_id, auth.user_id, "voucher.reopened", voucher_id);

    Ok(Json(updated))
}

/// `POST /api/v1/companies/{company_id}/memory`
pub async fn register_memory_rule(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(rule): Json<ClassificationMemoryRule>,
) -> Result<(StatusCode, Json<ClassificationMemoryRule>), ApiError> {
    if !auth.role.can_smmm_approve_or_export() {
        return Err(ApiError::Forbidden(
            "only OfficeOwner or Accountant may register classification memory rules".to_string(),
        ));
    }

    let mut store = state.store.write().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let memory = store
        .memory_stores
        .entry((auth.tenant_id, company_id))
        .or_insert_with(|| MemoryStore::new(default_mega_vendor_vkns()));

    memory
        .register_rule(rule.clone())
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    store.append_audit_log(
        auth.tenant_id,
        auth.user_id,
        "memory.registered",
        company_id,
    );

    Ok((StatusCode::CREATED, Json(rule)))
}

/// `DELETE /api/v1/companies/{company_id}/vouchers/{voucher_id}`
///
/// Only `Draft` vouchers may be deleted; `Approved` or `Exported` vouchers are protected.
pub async fn delete_draft_voucher(
    auth: AuthContext,
    State(state): State<AppState>,
    Path((company_id, voucher_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    if !auth.role.can_mutate_companies() {
        return Err(ApiError::Forbidden(
            "role is not permitted to delete vouchers".to_string(),
        ));
    }

    let mut store = state.store.write().expect("tenant store lock poisoned");
    ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

    let vouchers = store
        .vouchers
        .get_mut(&(auth.tenant_id, company_id))
        .ok_or_else(|| ApiError::NotFound(format!("voucher {voucher_id} not found")))?;

    let pos = vouchers
        .iter()
        .position(|v| v.id == voucher_id)
        .ok_or_else(|| ApiError::NotFound(format!("voucher {voucher_id} not found")))?;

    if vouchers[pos].approval_status != ApprovalStatus::Draft {
        return Err(ApiError::Conflict(
            "only Draft vouchers may be deleted; reopen first".to_string(),
        ));
    }

    vouchers.remove(pos);
    store.append_audit_log(auth.tenant_id, auth.user_id, "voucher.deleted", voucher_id);
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/audit-logs`
pub async fn list_audit_logs(
    auth: AuthContext,
    State(state): State<AppState>,
) -> Result<Json<Vec<AuditLogEntry>>, ApiError> {
    if auth.role == Role::ClientReadOnly {
        return Err(ApiError::Forbidden(
            "ClientReadOnly role may not view audit logs".to_string(),
        ));
    }

    let store = state.store.read().expect("tenant store lock poisoned");
    let logs = store
        .audit_logs
        .get(&auth.tenant_id)
        .cloned()
        .unwrap_or_default();
    Ok(Json(logs))
}

fn ensure_company_in_tenant(
    store: &crate::state::TenantStore,
    tenant_id: Uuid,
    company_id: Uuid,
) -> Result<(), ApiError> {
    let belongs = store
        .companies
        .get(&company_id)
        .is_some_and(|c| c.tenant_id == tenant_id);
    if !belongs {
        return Err(ApiError::NotFound(format!(
            "company {company_id} not found"
        )));
    }
    Ok(())
}
