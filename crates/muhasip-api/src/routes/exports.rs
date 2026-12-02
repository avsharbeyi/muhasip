use std::collections::HashSet;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use chrono::{Datelike, Utc};
use muhasip_domain::BookType;
use muhasip_export::{
    compute_kdv1_from_single_entry, compute_kdv1_from_vouchers, compute_kdv2_from_vouchers,
    export_luca_isletme_csv_cp1254, generate_gib_bdp_kdv1_xml, generate_gib_bdp_kdv2_xml,
    BdpTaxpayerInfo, ExportAdapter, ExportError, ExportedEntryRef, Kdv2Summary, LucaExportAdapter,
    PreFlightValidator,
};
use muhasip_ledger::{ApprovalStatus, JournalEntry, SingleEntryRecord};
use rust_decimal::Decimal;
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

#[derive(Debug, Deserialize)]
pub struct ExportGibBdpQuery {
    #[serde(rename = "type")]
    pub declaration_type: Option<String>,
    pub year: Option<i32>,
    pub month: Option<u8>,
    pub prev_carried_vat: Option<Decimal>,
}

/// `POST /api/v1/companies/{company_id}/exports/gib-bdp?type=kdv1|kdv2&year=2026&month=3&prev_carried_vat=0`
pub async fn export_gib_bdp(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Query(query): Query<ExportGibBdpQuery>,
) -> Result<Response, ApiError> {
    if !auth.role.can_smmm_approve_or_export() {
        return Err(ApiError::Forbidden(
            "only OfficeOwner or Accountant may export GIB BDP declarations".to_string(),
        ));
    }

    let decl_type = query
        .declaration_type
        .as_deref()
        .unwrap_or("kdv1")
        .trim()
        .to_ascii_lowercase();
    if decl_type != "kdv1" && decl_type != "kdv2" {
        return Err(ApiError::BadRequest(format!(
            "unsupported BDP declaration type '{decl_type}'; expected 'kdv1' or 'kdv2'"
        )));
    }

    let key = (auth.tenant_id, company_id);
    let (company, filtered_vouchers, filtered_single_entries) = {
        let store = state.store.read().expect("tenant store lock poisoned");
        let company = store
            .companies
            .get(&company_id)
            .filter(|c| c.tenant_id == auth.tenant_id)
            .cloned()
            .ok_or_else(|| ApiError::NotFound(format!("company {company_id} not found")))?;

        let vouchers: Vec<JournalEntry> = if company.profile.book_type == BookType::Bilanco {
            store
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
                        .filter(|v| query.year.is_none_or(|y| v.posting_date.year() == y))
                        .filter(|v| {
                            query
                                .month
                                .is_none_or(|m| v.posting_date.month() == u32::from(m))
                        })
                        .cloned()
                        .collect()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        let single_entries: Vec<SingleEntryRecord> =
            if company.profile.book_type != BookType::Bilanco {
                store
                    .single_entry_records
                    .get(&company_id)
                    .map(|list| {
                        list.iter()
                            .filter(|r| query.year.is_none_or(|y| r.record_date.year() == y))
                            .filter(|r| {
                                query
                                    .month
                                    .is_none_or(|m| r.record_date.month() == u32::from(m))
                            })
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default()
            } else {
                Vec::new()
            };

        (company, vouchers, single_entries)
    };

    let now = Utc::now();
    let bdp_year = query
        .year
        .unwrap_or_else(|| company.tax_year.map(i32::from).unwrap_or_else(|| now.year()));
    let bdp_month = query.month.unwrap_or_else(|| now.month() as u8);
    let prev_carried_vat = query.prev_carried_vat.unwrap_or(Decimal::ZERO);

    let info = BdpTaxpayerInfo::from_company(
        &company.profile,
        &company.title,
        &company.tax_office,
        bdp_year,
        bdp_month,
        prev_carried_vat,
    );

    let (output, audit_action) = match decl_type.as_str() {
        "kdv1" => {
            let summary = if company.profile.book_type == BookType::Bilanco {
                compute_kdv1_from_vouchers(&filtered_vouchers, &info)
            } else {
                compute_kdv1_from_single_entry(&filtered_single_entries, &info)
            };
            let xml = generate_gib_bdp_kdv1_xml(&info, &summary).map_err(|err| match err {
                ExportError::InvalidBdpInput(msg) => ApiError::BadRequest(msg),
                other => ApiError::Internal(other.to_string()),
            })?;
            (xml, "export.gib_bdp_kdv1")
        }
        "kdv2" => {
            let summary = if company.profile.book_type == BookType::Bilanco {
                compute_kdv2_from_vouchers(&filtered_vouchers)
            } else {
                let mut withheld = Decimal::ZERO;
                let mut count = 0usize;
                for rec in &filtered_single_entries {
                    if rec.vat2_pending_try > Decimal::ZERO {
                        withheld += rec.vat2_pending_try;
                        count += 1;
                    }
                }
                Kdv2Summary {
                    withheld_vat_payable_try: withheld.round_dp(2),
                    entry_count: count,
                }
            };
            let xml = generate_gib_bdp_kdv2_xml(&info, &summary).map_err(|err| match err {
                ExportError::InvalidBdpInput(msg) => ApiError::BadRequest(msg),
                other => ApiError::Internal(other.to_string()),
            })?;
            (xml, "export.gib_bdp_kdv2")
        }
        _ => unreachable!(),
    };

    {
        let mut store = state.store.write().expect("tenant store lock poisoned");
        store.append_audit_log(auth.tenant_id, auth.user_id, audit_action, company_id);
    }

    let disposition = format!("attachment; filename=\"{}\"", output.filename);
    let mut response = (StatusCode::OK, output.xml.into_bytes()).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/xml; charset=utf-8"),
    );
    if let Ok(disp_val) = HeaderValue::from_str(&disposition) {
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, disp_val);
    }

    Ok(response)
}

/// `POST /api/v1/companies/{company_id}/exports/luca-isletme`
pub async fn export_luca_isletme(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
) -> Result<Response, ApiError> {
    if !auth.role.can_smmm_approve_or_export() {
        return Err(ApiError::Forbidden(
            "only OfficeOwner or Accountant may export Luca Isletme CSV".to_string(),
        ));
    }

    let (tax_token, records) = {
        let store = state.store.read().expect("tenant store lock poisoned");
        let company = store
            .companies
            .get(&company_id)
            .filter(|c| c.tenant_id == auth.tenant_id)
            .ok_or_else(|| ApiError::NotFound(format!("company {company_id} not found")))?;

        let tax_token = company
            .profile
            .vkn
            .as_ref()
            .map(|v| v.as_str().to_string())
            .or_else(|| company.profile.tckn.as_ref().map(|t| t.as_str().to_string()))
            .unwrap_or_else(|| company_id.to_string());

        let records = store
            .single_entry_records
            .get(&company_id)
            .cloned()
            .unwrap_or_default();

        (tax_token, records)
    };

    let bytes = export_luca_isletme_csv_cp1254(&records).map_err(|err| match err {
        ExportError::NoEntriesToExport => ApiError::Conflict(err.to_string()),
        other => ApiError::Internal(other.to_string()),
    })?;

    {
        let mut store = state.store.write().expect("tenant store lock poisoned");
        store.append_audit_log(
            auth.tenant_id,
            auth.user_id,
            "export.luca_isletme",
            company_id,
        );
    }

    let filename = format!("luca_isletme_{tax_token}.csv");
    let disposition = format!("attachment; filename=\"{filename}\"");
    let mut response = (StatusCode::OK, bytes).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=windows-1254"),
    );
    if let Ok(disp_val) = HeaderValue::from_str(&disposition) {
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, disp_val);
    }

    Ok(response)
}
