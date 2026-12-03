use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::Json;
use chrono::{NaiveDate, Utc};
use muhasip_billing::{QuotaDecision, QuotaEnforcer};
use muhasip_domain::{BookType, CompanyProfile, DocumentDirection};
use muhasip_ledger::{
    build_single_entry_records, build_tdhp_voucher, CounterpartyAccounts, JournalEntry,
    SingleEntryOutcome, SingleEntryRecord,
};
use muhasip_parsers::{parse_ubl_tr_invoice, unpack_zip_safely, ParserError, ZipLimits};
use muhasip_rules::{ClassifiedLine, ExpensePolicy, MemoryStore, RuleOutcome};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::auth::AuthContext;
use crate::state::{
    default_mega_vendor_vkns, ApiError, AppState, DocumentFileRecord, DocumentRecord,
    DocumentStatus, ExtractionJobRecord, ExtractionJobType,
};

#[derive(Debug, Deserialize)]
struct JsonUploadPayload {
    filename: String,
    content_base64: String,
}

#[derive(Debug, Serialize)]
pub struct UploadDocumentResponse {
    pub documents_created: usize,
    pub vouchers_created: usize,
    pub single_entry_created: usize,
    pub pending_cash_settlement: usize,
    pub jobs_queued: usize,
    pub warnings: Vec<String>,
}

/// `POST /api/v1/companies/{company_id}/documents/upload`
///
/// Accepts either raw file bytes with an optional `X-Filename` header (default `"invoice.xml"`)
/// or JSON `{ "filename": "...", "content_base64": "..." }`.
pub async fn upload_document(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<UploadDocumentResponse>), ApiError> {
    if !auth.role.can_upload_documents() {
        return Err(ApiError::Forbidden(
            "role is not permitted to upload documents".to_string(),
        ));
    }

    let (filename, raw_bytes) = extract_filename_and_bytes(&headers, &body)?;
    let payment_date = extract_payment_date(&headers)?;
    if raw_bytes.is_empty() {
        return Err(ApiError::BadRequest(
            "uploaded file body cannot be empty".to_string(),
        ));
    }

    let sha256 = compute_sha256(&raw_bytes);
    let key = (auth.tenant_id, company_id);

    let (company_profile, memory_snapshot, existing_ettns) = {
        let store = state.store.read().expect("tenant store lock poisoned");
        let company = store
            .companies
            .get(&company_id)
            .filter(|c| c.tenant_id == auth.tenant_id)
            .ok_or_else(|| ApiError::NotFound(format!("company {company_id} not found")))?;

        let is_dup_file = store
            .document_files
            .get(&key)
            .is_some_and(|files| files.iter().any(|f| f.sha256 == sha256));
        if is_dup_file {
            return Err(ApiError::Conflict(format!(
                "duplicate file already uploaded (sha256={sha256})"
            )));
        }

        let memory = store
            .memory_stores
            .get(&key)
            .cloned()
            .unwrap_or_else(|| MemoryStore::new(default_mega_vendor_vkns()));

        let ettns: Vec<String> = store
            .documents
            .get(&key)
            .map(|docs| docs.iter().filter_map(|d| d.ettn.clone()).collect())
            .unwrap_or_default();

        (company.profile.clone(), memory, ettns)
    };

    let ext = file_extension_lower(&filename);

    // For non-XML / non-ZIP uploads (PDF, JPG, PNG, etc.), enforce OCR quota before persisting.
    if ext != "xml" && ext != "zip" {
        let mut store = state.store.write().expect("tenant store lock poisoned");
        let tenant = store
            .tenants
            .get_mut(&auth.tenant_id)
            .ok_or_else(|| ApiError::NotFound("tenant not found".to_string()))?;
        let mut limits = tenant.plan_tier.limits();
        limits.monthly_ocr_limit = limits
            .monthly_ocr_limit
            .saturating_add(tenant.extra_ocr_credits);
        if let QuotaDecision::Exceeded {
            resource,
            used,
            hard_limit,
        } = QuotaEnforcer::check_ocr_job(&limits, &tenant.usage, 1)
        {
            return Err(ApiError::QuotaExceeded {
                resource,
                used,
                hard_limit,
            });
        }

        let file_id = Uuid::new_v4();
        let storage_key = format!(
            "tenants/{}/companies/{}/files/{}_{}",
            auth.tenant_id,
            company_id,
            file_id,
            sanitize_filename(&filename)
        );
        state
            .storage
            .put_object(&storage_key, &raw_bytes)
            .map_err(|e| ApiError::Internal(format!("failed to store uploaded file: {e}")))?;

        let now = Utc::now();
        store
            .document_files
            .entry(key)
            .or_default()
            .push(DocumentFileRecord {
                id: file_id,
                tenant_id: auth.tenant_id,
                company_id,
                filename: filename.clone(),
                sha256,
                storage_key: storage_key.clone(),
                size_bytes: raw_bytes.len(),
                created_at: now,
            });

        let doc_id = Uuid::new_v4();
        store
            .documents
            .entry(key)
            .or_default()
            .push(DocumentRecord {
                id: doc_id,
                tenant_id: auth.tenant_id,
                company_id,
                file_id,
                filename: filename.clone(),
                ettn: None,
                status: DocumentStatus::Queued,
                normalized: None,
                created_at: now,
            });

        store
            .extraction_jobs
            .entry(key)
            .or_default()
            .push(ExtractionJobRecord {
                id: Uuid::new_v4(),
                tenant_id: auth.tenant_id,
                company_id,
                document_id: doc_id,
                job_type: ExtractionJobType::OcrExtract,
                status: "queued".to_string(),
                payload: json!({
                    "filename": filename,
                    "storage_key": storage_key,
                }),
                lease_token: None,
                leased_by: None,
                lease_expires_at: None,
                attempt_count: 0,
                confidence: None,
                result: None,
                created_at: now,
            });

        if let Some(t) = store.tenants.get_mut(&auth.tenant_id) {
            t.usage.monthly_ocr_used = t.usage.monthly_ocr_used.saturating_add(1);
        }

        return Ok((
            StatusCode::CREATED,
            Json(UploadDocumentResponse {
                documents_created: 1,
                vouchers_created: 0,
                single_entry_created: 0,
                pending_cash_settlement: 0,
                jobs_queued: 1,
                warnings: Vec::new(),
            }),
        ));
    }

    // Layer 1 deterministic path: .xml or .zip
    let xml_entries: Vec<(String, Vec<u8>)> = if ext == "zip" {
        let extracted = unpack_zip_safely(&raw_bytes, ZipLimits::default())
            .map_err(|e| ApiError::BadRequest(format!("invalid ZIP archive: {e}")))?;
        extracted
            .into_iter()
            .filter(|f| file_extension_lower(&f.path) == "xml")
            .map(|f| (f.path, f.bytes))
            .collect()
    } else {
        vec![(filename.clone(), raw_bytes.clone())]
    };

    let is_zip = ext == "zip";
    let file_id = Uuid::new_v4();
    let storage_key = format!(
        "tenants/{}/companies/{}/files/{}_{}",
        auth.tenant_id,
        company_id,
        file_id,
        sanitize_filename(&filename)
    );

    let mut seen_ettns = existing_ettns;
    let mut new_docs: Vec<DocumentRecord> = Vec::new();
    let mut new_vouchers: Vec<JournalEntry> = Vec::new();
    let mut new_single_entries: Vec<SingleEntryRecord> = Vec::new();
    let mut pending_cash_settlement: usize = 0;
    let mut new_jobs: Vec<ExtractionJobRecord> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut deterministic_count: u32 = 0;

    for (xml_name, xml_bytes) in xml_entries {
        process_xml_invoice(
            &state,
            auth.tenant_id,
            company_id,
            file_id,
            &xml_name,
            &xml_bytes,
            &company_profile,
            &memory_snapshot,
            payment_date,
            is_zip,
            &mut seen_ettns,
            &mut new_docs,
            &mut new_vouchers,
            &mut new_single_entries,
            &mut pending_cash_settlement,
            &mut new_jobs,
            &mut warnings,
            &mut deterministic_count,
        )?;
    }

    state
        .storage
        .put_object(&storage_key, &raw_bytes)
        .map_err(|e| ApiError::Internal(format!("failed to store uploaded file: {e}")))?;

    let documents_created = new_docs.len();
    let vouchers_created = new_vouchers.len();
    let single_entry_created = new_single_entries.len();
    let jobs_queued = new_jobs.len();

    {
        let mut store = state.store.write().expect("tenant store lock poisoned");
        store
            .document_files
            .entry(key)
            .or_default()
            .push(DocumentFileRecord {
                id: file_id,
                tenant_id: auth.tenant_id,
                company_id,
                filename,
                sha256,
                storage_key,
                size_bytes: raw_bytes.len(),
                created_at: Utc::now(),
            });
        store.documents.entry(key).or_default().extend(new_docs);
        store.vouchers.entry(key).or_default().extend(new_vouchers);
        if !new_single_entries.is_empty() {
            store
                .single_entry_records
                .entry(company_id)
                .or_default()
                .extend(new_single_entries);
        }
        store
            .extraction_jobs
            .entry(key)
            .or_default()
            .extend(new_jobs);

        if let Some(tenant) = store.tenants.get_mut(&auth.tenant_id) {
            tenant.usage.monthly_deterministic_docs = tenant
                .usage
                .monthly_deterministic_docs
                .saturating_add(deterministic_count);
        }
    }

    Ok((
        StatusCode::CREATED,
        Json(UploadDocumentResponse {
            documents_created,
            vouchers_created,
            single_entry_created,
            pending_cash_settlement,
            jobs_queued,
            warnings,
        }),
    ))
}

#[allow(clippy::too_many_arguments)]
fn process_xml_invoice(
    state: &AppState,
    tenant_id: Uuid,
    company_id: Uuid,
    file_id: Uuid,
    xml_name: &str,
    xml_bytes: &[u8],
    company: &CompanyProfile,
    memory: &MemoryStore,
    payment_date: Option<NaiveDate>,
    is_zip: bool,
    seen_ettns: &mut Vec<String>,
    new_docs: &mut Vec<DocumentRecord>,
    new_vouchers: &mut Vec<JournalEntry>,
    new_single_entries: &mut Vec<SingleEntryRecord>,
    pending_cash_settlement: &mut usize,
    _new_jobs: &mut Vec<ExtractionJobRecord>,
    warnings: &mut Vec<String>,
    deterministic_count: &mut u32,
) -> Result<(), ApiError> {
    let now = Utc::now();
    let parsed = match parse_ubl_tr_invoice(xml_bytes, company) {
        Ok(doc) => doc,
        Err(ParserError::WrongCompanyVkn { expected, found }) => {
            new_docs.push(DocumentRecord {
                id: Uuid::new_v4(),
                tenant_id,
                company_id,
                file_id,
                filename: xml_name.to_string(),
                ettn: None,
                status: DocumentStatus::WrongCompanyVkn,
                normalized: None,
                created_at: now,
            });
            warnings.push(format!(
                "{xml_name}: wrong company VKN (expected {expected}, found {found})"
            ));
            return Ok(());
        }
        Err(err) => {
            if is_zip {
                warnings.push(format!("{xml_name}: failed to parse XML ({err})"));
                return Ok(());
            }
            return Err(ApiError::BadRequest(format!(
                "invalid UBL-TR XML '{xml_name}': {err}"
            )));
        }
    };

    if let Some(ettn) = parsed.ettn.as_deref() {
        if seen_ettns.iter().any(|existing| existing == ettn) {
            if is_zip {
                warnings.push(format!("{xml_name}: duplicate ETTN '{ettn}' skipped"));
                return Ok(());
            }
            return Err(ApiError::Conflict(format!(
                "duplicate invoice ETTN '{ettn}'"
            )));
        }
        seen_ettns.push(ettn.to_string());
    }

    let tax_params = state
        .tax_params
        .resolve_for_date(parsed.document_date)
        .map_err(|e| ApiError::BadRequest(format!("tax parameter lookup failed: {e}")))?;

    match state
        .rule_engine
        .classify(&parsed, company, tax_params, memory)
    {
        RuleOutcome::Resolved(classified_lines) => {
            if company.book_type == BookType::Bilanco {
                let voucher = build_tdhp_voucher(
                    &parsed,
                    &classified_lines,
                    company,
                    parsed.document_date,
                    &CounterpartyAccounts::default(),
                )
                .map_err(|e| ApiError::BadRequest(format!("voucher generation failed: {e}")))?;

                new_docs.push(DocumentRecord {
                    id: parsed.id,
                    tenant_id,
                    company_id,
                    file_id,
                    filename: xml_name.to_string(),
                    ettn: parsed.ettn.clone(),
                    status: DocumentStatus::NeedsReview,
                    normalized: Some(parsed),
                    created_at: now,
                });
                new_vouchers.push(voucher);
                *deterministic_count = deterministic_count.saturating_add(1);
            } else {
                let outcome = build_single_entry_records(
                    &parsed,
                    &classified_lines,
                    company,
                    parsed.document_date,
                    payment_date,
                )
                .map_err(|e| {
                    ApiError::BadRequest(format!("single-entry booking failed: {e}"))
                })?;

                match outcome {
                    SingleEntryOutcome::Booked(records) => {
                        new_single_entries.extend(records);
                        *deterministic_count = deterministic_count.saturating_add(1);
                    }
                    SingleEntryOutcome::PendingCashSettlement { reason, .. } => {
                        *pending_cash_settlement = pending_cash_settlement.saturating_add(1);
                        warnings.push(format!("{xml_name}: {reason}"));
                    }
                }

                new_docs.push(DocumentRecord {
                    id: parsed.id,
                    tenant_id,
                    company_id,
                    file_id,
                    filename: xml_name.to_string(),
                    ettn: parsed.ettn.clone(),
                    status: DocumentStatus::NeedsReview,
                    normalized: Some(parsed),
                    created_at: now,
                });
            }
        }
        RuleOutcome::NeedsAiClassification(_prompt) => {
            // UBL-TR XML amounts and VAT are 100% deterministic. Never hide the invoice in a
            // silent queue without a draft voucher; classify unmatched lines into the sector
            // default TDHP account (600 for sales, 153 for trade/food NACE, 770 otherwise)
            // and flag a review warning for the SMMM.
            let is_trade_or_food_nace = company.primary_nace.starts_with("45.")
                || company.primary_nace.starts_with("46.")
                || company.primary_nace.starts_with("47.")
                || company.primary_nace.starts_with("56.");
            let default_account = match parsed.direction {
                DocumentDirection::Sale => "600",
                DocumentDirection::SaleReturn => "610",
                DocumentDirection::Purchase | DocumentDirection::PurchaseReturn
                    if is_trade_or_food_nace =>
                {
                    "153"
                }
                DocumentDirection::Purchase | DocumentDirection::PurchaseReturn => "770",
            };

            let fallback_lines: Vec<ClassifiedLine> = parsed
                .lines
                .iter()
                .map(|line| {
                    let vat2_pending = parsed.direction == DocumentDirection::Purchase
                        && line.tevkifat_amount > Decimal::ZERO;
                    ClassifiedLine {
                        line_no: line.line_no,
                        description: line.description.clone(),
                        target_account: default_account.to_string(),
                        kkeg_account: None,
                        expense_policy: ExpensePolicy::FullDeductible,
                        line_extension_amount: line.line_extension_amount,
                        vat_rate: line.vat_rate,
                        vat_amount: line.vat_amount,
                        tevkifat_ratio: line.tevkifat_ratio,
                        tevkifat_amount: line.tevkifat_amount,
                        vat2_pending_payment: vat2_pending,
                        emit_memo_950_951: false,
                        deductible_ratio: Decimal::ONE,
                        kkeg_ratio: Decimal::ZERO,
                        confidence: Decimal::new(60, 2),
                    }
                })
                .collect();

            if company.book_type == BookType::Bilanco {
                let voucher = build_tdhp_voucher(
                    &parsed,
                    &fallback_lines,
                    company,
                    parsed.document_date,
                    &CounterpartyAccounts::default(),
                )
                .map_err(|e| {
                    ApiError::BadRequest(format!("voucher generation failed: {e}"))
                })?;

                new_docs.push(DocumentRecord {
                    id: parsed.id,
                    tenant_id,
                    company_id,
                    file_id,
                    filename: xml_name.to_string(),
                    ettn: parsed.ettn.clone(),
                    status: DocumentStatus::NeedsReview,
                    normalized: Some(parsed),
                    created_at: now,
                });
                new_vouchers.push(voucher);
                *deterministic_count = deterministic_count.saturating_add(1);
                warnings.push(format!(
                    "{xml_name}: varsayılan TDHP hesabına ({default_account}) taslak olarak atandı; SMMM onayı önerilir"
                ));
            } else {
                let outcome = build_single_entry_records(
                    &parsed,
                    &fallback_lines,
                    company,
                    parsed.document_date,
                    payment_date,
                )
                .map_err(|e| {
                    ApiError::BadRequest(format!("single-entry booking failed: {e}"))
                })?;

                match outcome {
                    SingleEntryOutcome::Booked(records) => {
                        new_single_entries.extend(records);
                        *deterministic_count = deterministic_count.saturating_add(1);
                    }
                    SingleEntryOutcome::PendingCashSettlement { reason, .. } => {
                        *pending_cash_settlement = pending_cash_settlement.saturating_add(1);
                        warnings.push(format!("{xml_name}: {reason}"));
                    }
                }

                new_docs.push(DocumentRecord {
                    id: parsed.id,
                    tenant_id,
                    company_id,
                    file_id,
                    filename: xml_name.to_string(),
                    ettn: parsed.ettn.clone(),
                    status: DocumentStatus::NeedsReview,
                    normalized: Some(parsed),
                    created_at: now,
                });
            }
        }
    }

    Ok(())
}

fn extract_payment_date(headers: &HeaderMap) -> Result<Option<NaiveDate>, ApiError> {
    let Some(raw_val) = headers.get("x-payment-date") else {
        return Ok(None);
    };
    let text = raw_val
        .to_str()
        .map_err(|_| ApiError::BadRequest("X-Payment-Date header must be valid ASCII".to_string()))?
        .trim();
    if text.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| {
            ApiError::BadRequest(format!(
                "invalid X-Payment-Date '{text}'; expected YYYY-MM-DD"
            ))
        })
}

fn extract_filename_and_bytes(
    headers: &HeaderMap,
    body: &Bytes,
) -> Result<(String, Vec<u8>), ApiError> {
    let is_json = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.to_ascii_lowercase().contains("application/json"));

    if is_json {
        let payload: JsonUploadPayload = serde_json::from_slice(body)
            .map_err(|e| ApiError::BadRequest(format!("invalid JSON upload payload: {e}")))?;
        let decoded = decode_base64(&payload.content_base64)
            .map_err(|e| ApiError::BadRequest(format!("invalid base64 content: {e}")))?;
        let filename = if payload.filename.trim().is_empty() {
            "invoice.xml".to_string()
        } else {
            payload.filename.trim().to_string()
        };
        Ok((filename, decoded))
    } else {
        let filename = headers
            .get("x-filename")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("invoice.xml")
            .to_string();
        Ok((filename, body.to_vec()))
    }
}

fn compute_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn file_extension_lower(filename: &str) -> String {
    filename
        .rsplit_once('.')
        .map(|(_, ext)| ext.trim().to_ascii_lowercase())
        .unwrap_or_default()
}

fn sanitize_filename(filename: &str) -> String {
    filename
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn decode_base64(input: &str) -> Result<Vec<u8>, &'static str> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.len() % 4 != 0 {
        return Err("base64 length must be a multiple of 4");
    }

    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    for chunk in clean.chunks_exact(4) {
        let a = b64_val(chunk[0])?;
        let b = b64_val(chunk[1])?;
        out.push((a << 2) | (b >> 4));

        if chunk[2] != b'=' {
            let c = b64_val(chunk[2])?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = b64_val(chunk[3])?;
                out.push((c << 6) | d);
            }
        } else if chunk[3] != b'=' {
            return Err("invalid base64 padding");
        }
    }

    Ok(out)
}

fn b64_val(byte: u8) -> Result<u8, &'static str> {
    match byte {
        b'A'..=b'Z' => Ok(byte - b'A'),
        b'a'..=b'z' => Ok(byte - b'a' + 26),
        b'0'..=b'9' => Ok(byte - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        _ => Err("invalid base64 character"),
    }
}
