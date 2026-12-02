use std::collections::HashSet;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use chrono::Utc;
use muhasip_export::{
    ExportAdapter, ExportError, ExportedEntryRef, LucaExportAdapter, PreFlightValidator,
};
use muhasip_ledger::{ApprovalStatus, JournalEntry};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::AuthContext;
use crate::state::{ApiError, AppState, ExportBatchRecord, PreFlightIssueDto};

#[derive(Debug, Deserialize)]
pub struct ExportLucaQuery {
    pub format: Option<String>,
}

/// `POST /api/v1/companies/{company_id}/exports/luca?format=xlsx|csv`
pub async fn export_luca(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Query(query): Query<ExportLucaQuery>,
) -> Result<Response, ApiError> {
    if !auth.role.can_smmm_approve_or_export() {
        return Err(ApiError::Forbidden(
            "only OfficeOwner or Accountant may export vouchers to Luca".to_string(),
        ));
    }

    let format = query
        .format
        .as_deref()
        .unwrap_or("xlsx")
        .trim()
        .to_ascii_lowercase();
    if format != "xlsx" && format != "csv" {
        return Err(ApiError::BadRequest(format!(
            "unsupported export format '{format}'; expected 'xlsx' or 'csv'"
        )));
    }

    let key = (auth.tenant_id, company_id);
    let (candidates, accounts, is_edefter, prev_exported) = {
        let store = state.store.read().expect("tenant store lock poisoned");
        let company = store
            .companies
            .get(&company_id)
            .filter(|c| c.tenant_id == auth.tenant_id)
            .ok_or_else(|| ApiError::NotFound(format!("company {company_id} not found")))?;

        let candidates: Vec<JournalEntry> = store
            .vouchers
            .get(&key)
            .map(|list| {
                list.iter()
                    .filter(|v| {
                        matches!(
                            v.approval_status,
                            ApprovalStatus::Approved | ApprovalStatus::Exported
                        )
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();

        let accounts = store.accounts.get(&key).cloned().unwrap_or_default();

        let prev_exported: Vec<ExportedEntryRef> = store
            .export_batches
            .get(&key)
            .map(|batches| {
                batches
                    .iter()
                    .flat_map(|b| b.exported_entries.iter().copied())
                    .collect()
            })
            .unwrap_or_default();

        (
            candidates,
            accounts,
            company.profile.is_edefter_subject,
            prev_exported,
        )
    };

    if candidates.is_empty() {
        return Err(ApiError::Conflict(
            "no approved entries available to export".to_string(),
        ));
    }

    let report = PreFlightValidator::validate_phase1(&candidates, &accounts, is_edefter);
    if !report.is_valid() {
        let issues: Vec<PreFlightIssueDto> =
            report.issues.iter().map(PreFlightIssueDto::from).collect();
        return Err(ApiError::PreFlightFailed(issues));
    }

    let adapter = LucaExportAdapter;
    let output = match format.as_str() {
        "xlsx" => adapter.export(&candidates, &prev_exported),
        "csv" => adapter.export_csv_cp1254(&candidates, &prev_exported),
        _ => unreachable!(),
    }
    .map_err(|err| match err {
        ExportError::NoEntriesToExport => ApiError::Conflict(err.to_string()),
        other => ApiError::Internal(other.to_string()),
    })?;

    let exported_ids: HashSet<Uuid> = output
        .exported_entries
        .iter()
        .map(|e| e.journal_entry_id)
        .collect();
    let batch_id = Uuid::new_v4();

    {
        let mut store = state.store.write().expect("tenant store lock poisoned");
        if let Some(vouchers) = store.vouchers.get_mut(&key) {
            for voucher in vouchers.iter_mut() {
                if exported_ids.contains(&voucher.id) {
                    voucher.approval_status = ApprovalStatus::Exported;
                }
            }
        }

        store
            .export_batches
            .entry(key)
            .or_default()
            .push(ExportBatchRecord {
                id: batch_id,
                tenant_id: auth.tenant_id,
                company_id,
                format: format.clone(),
                filename: output.filename.clone(),
                exported_entries: output.exported_entries,
                created_at: Utc::now(),
            });

        store.append_audit_log(auth.tenant_id, auth.user_id, "export.luca", batch_id);
    }

    let content_type = if format == "xlsx" {
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    } else {
        "text/csv; charset=windows-1254"
    };
    let disposition = format!("attachment; filename=\"{}\"", output.filename);

    let mut response = (StatusCode::OK, output.bytes).into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    if let Ok(disp_val) = HeaderValue::from_str(&disposition) {
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, disp_val);
    }

    Ok(response)
}
