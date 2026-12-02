use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{NaiveDate, Utc};
use muhasip_export::{
    export_indirilecek_kdv_xlsx, export_yuklenilen_kdv_xlsx,
    extract_indirilecek_kdv_rows_from_vouchers, YuklenilenKdvRow,
};
use muhasip_ledger::{compute_trial_balance, ApprovalStatus, JournalEntry, TrialBalanceRow};
use muhasip_rules::{
    analyze_financial_risks, analyze_sgk_incentives, simulate_passenger_car_purchase,
    simulate_sahis_vs_ltd, CarPurchaseSimulation, EntityComparisonSimulation, FinancialRiskInput,
    FinancialRiskReport, SgkEmployeeInput, SgkIncentiveReport, DEFAULT_STANDARD_KV_RATE,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::AuthContext;
use crate::state::{ApiError, AppState, TenantStore};

const XLSX_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

// ---------------------------------------------------------------------------
// 1. GİB KDV İade XLSX Export (İndirilecek & Yüklenilen)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct ExportKdvIadeQuery {
    pub kind: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ExportYuklenilenKdvRequest {
    #[serde(default)]
    pub export_sales_try: Option<Decimal>,
    #[serde(default)]
    pub max_vat_rate: Option<Decimal>,
    #[serde(default)]
    pub rows: Option<Vec<YuklenilenKdvRow>>,
}

/// `POST /api/v1/companies/{company_id}/exports/kdv-iade?kind=indirilecek|yuklenilen`
pub async fn export_kdv_iade(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Query(query): Query<ExportKdvIadeQuery>,
    body: Bytes,
) -> Result<Response, ApiError> {
    if !auth.role.can_smmm_approve_or_export() {
        return Err(ApiError::Forbidden(
            "only OfficeOwner or Accountant may export KDV Iade workbooks".to_string(),
        ));
    }

    let kind = query
        .kind
        .as_deref()
        .unwrap_or("indirilecek")
        .trim()
        .to_ascii_lowercase();
    if kind != "indirilecek" && kind != "yuklenilen" {
        return Err(ApiError::BadRequest(format!(
            "unsupported KDV Iade export kind '{kind}'; expected 'indirilecek' or 'yuklenilen'"
        )));
    }

    let key = (auth.tenant_id, company_id);
    let (approved_vouchers, doc_meta): (
        Vec<JournalEntry>,
        std::collections::HashMap<String, (Option<String>, Option<String>, Option<String>)>,
    ) = {
        let store = state.store.read().expect("tenant store lock poisoned");
        ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

        let vouchers = store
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

        let meta = store
            .documents
            .get(&key)
            .map(|docs| {
                docs.iter()
                    .filter_map(|d| {
                        d.normalized.as_ref().map(|n| {
                            (
                                n.id.to_string(),
                                (
                                    n.doc_no.clone(),
                                    n.counterparty_vkn.clone(),
                                    n.counterparty_name.clone(),
                                ),
                            )
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        (vouchers, meta)
    };

    let enrich_rows = |mut rows: Vec<muhasip_export::IndirilecekKdvRow>| {
        for row in &mut rows {
            if let Some((doc_no, vkn, title)) = doc_meta.get(&row.invoice_no) {
                if let Some(no) = doc_no.as_deref().filter(|s| !s.trim().is_empty()) {
                    row.invoice_no = no.trim().to_string();
                }
                if row.seller_vkn.is_empty() {
                    if let Some(v) = vkn.as_deref().filter(|s| !s.trim().is_empty()) {
                        row.seller_vkn = v.trim().to_string();
                    }
                }
                if let Some(t) = title.as_deref().filter(|s| !s.trim().is_empty()) {
                    row.seller_title = t.trim().to_string();
                }
            }
        }
        rows
    };

    match kind.as_str() {
        "indirilecek" => {
            let rows = enrich_rows(extract_indirilecek_kdv_rows_from_vouchers(&approved_vouchers));
            let row_count = rows.len();
            let bytes = export_indirilecek_kdv_xlsx(&rows)
                .map_err(|e| ApiError::Internal(format!("failed to generate indirilecek KDV xlsx: {e}")))?;

            {
                let mut store = state.store.write().expect("tenant store lock poisoned");
                store.append_audit_log(
                    auth.tenant_id,
                    auth.user_id,
                    "export.kdv_iade_indirilecek",
                    company_id,
                );
            }

            let mut response = build_xlsx_response(bytes, "indirilecek_kdv_listesi.xlsx");
            if let Ok(val) = HeaderValue::from_str(&row_count.to_string()) {
                response
                    .headers_mut()
                    .insert(HeaderName::from_static("x-kdv-iade-row-count"), val);
            }
            Ok(response)
        }
        "yuklenilen" => {
            let req: ExportYuklenilenKdvRequest = if body.is_empty() {
                ExportYuklenilenKdvRequest::default()
            } else {
                serde_json::from_slice(&body).map_err(|e| {
                    ApiError::BadRequest(format!("invalid yuklenilen KDV request body: {e}"))
                })?
            };

            let export_sales_try = req.export_sales_try.unwrap_or(Decimal::ZERO);
            let max_vat_rate = req.max_vat_rate.unwrap_or(Decimal::new(20, 2));
            let rows: Vec<YuklenilenKdvRow> = match req.rows {
                Some(explicit_rows) => explicit_rows,
                None => enrich_rows(extract_indirilecek_kdv_rows_from_vouchers(&approved_vouchers))
                    .into_iter()
                    .map(|r| YuklenilenKdvRow {
                        invoice_date: r.invoice_date,
                        invoice_no: r.invoice_no,
                        seller_title: r.seller_title,
                        seller_vkn: r.seller_vkn,
                        item_description: r.item_description,
                        net_amount_try: r.net_amount_try,
                        total_vat_try: r.vat_amount_try,
                        loaded_vat_try: r.vat_amount_try,
                        period: r.period,
                    })
                    .collect(),
            };

            let output = export_yuklenilen_kdv_xlsx(&rows, export_sales_try, max_vat_rate)
                .map_err(|e| ApiError::Internal(format!("failed to generate yuklenilen KDV xlsx: {e}")))?;

            {
                let mut store = state.store.write().expect("tenant store lock poisoned");
                store.append_audit_log(
                    auth.tenant_id,
                    auth.user_id,
                    "export.kdv_iade_yuklenilen",
                    company_id,
                );
            }

            let mut response = build_xlsx_response(output.bytes, &output.filename);
            if let Ok(val) = HeaderValue::from_str(&output.row_count.to_string()) {
                response
                    .headers_mut()
                    .insert(HeaderName::from_static("x-kdv-iade-row-count"), val);
            }
            if let Ok(val) = HeaderValue::from_str(&output.total_loaded_vat_try.to_string()) {
                response.headers_mut().insert(
                    HeaderName::from_static("x-kdv-iade-total-loaded-vat"),
                    val,
                );
            }
            if let Ok(val) = HeaderValue::from_str(&output.exceeds_statutory_cap.to_string()) {
                response
                    .headers_mut()
                    .insert(HeaderName::from_static("x-kdv-iade-exceeds-cap"), val);
            }
            Ok(response)
        }
        _ => unreachable!(),
    }
}

fn build_xlsx_response(bytes: Vec<u8>, filename: &str) -> Response {
    let disposition = format!("attachment; filename=\"{filename}\"");
    let mut response = (StatusCode::OK, bytes).into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(XLSX_CONTENT_TYPE));
    if let Ok(disp_val) = HeaderValue::from_str(&disposition) {
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, disp_val);
    }
    response
}

// ---------------------------------------------------------------------------
// 2. SGK Employer Incentive Analyzer (5510 / 6111)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct SgkIncentiveRequest {
    pub employees: Vec<SgkEmployeeInput>,
}

/// `POST /api/v1/companies/{company_id}/analytics/sgk-incentives`
pub async fn analyze_sgk_incentives_route(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(req): Json<SgkIncentiveRequest>,
) -> Result<Json<SgkIncentiveReport>, ApiError> {
    {
        let store = state.store.read().expect("tenant store lock poisoned");
        ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;
    }

    let report = analyze_sgk_incentives(&req.employees);
    Ok(Json(report))
}

// ---------------------------------------------------------------------------
// 3. Kasa (100) / Ortaklar (131) Adat & Financial Risk Engine
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Deserialize)]
pub struct RiskAdatRequest {
    #[serde(default)]
    pub annual_adat_interest_rate: Option<Decimal>,
    #[serde(default)]
    pub days: Option<u32>,
    #[serde(default)]
    pub cash_safe_threshold_try: Option<Decimal>,
    #[serde(default)]
    pub cash_100_balance_try: Option<Decimal>,
    #[serde(default)]
    pub partner_131_balance_try: Option<Decimal>,
    #[serde(default)]
    pub bank_102_balance_try: Option<Decimal>,
    #[serde(default)]
    pub carried_vat_190_try: Option<Decimal>,
    #[serde(default)]
    pub monthly_sales_try: Option<Decimal>,
}

/// `POST /api/v1/companies/{company_id}/analytics/risk-adat`
pub async fn analyze_risk_adat_route(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(req): Json<RiskAdatRequest>,
) -> Result<Json<FinancialRiskReport>, ApiError> {
    let needs_live_tb = req.cash_100_balance_try.is_none()
        || req.partner_131_balance_try.is_none()
        || req.bank_102_balance_try.is_none()
        || req.carried_vat_190_try.is_none()
        || req.monthly_sales_try.is_none();

    let live_tb = {
        let store = state.store.read().expect("tenant store lock poisoned");
        ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;

        if needs_live_tb {
            let key = (auth.tenant_id, company_id);
            let opening = store
                .opening_balances
                .get(&key)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let vouchers = store.vouchers.get(&key).map(Vec::as_slice).unwrap_or(&[]);
            Some(compute_trial_balance(opening, vouchers))
        } else {
            None
        }
    };

    let tb_rows: &[TrialBalanceRow] = live_tb
        .as_ref()
        .map(|tb| tb.rows.as_slice())
        .unwrap_or(&[]);

    let input = FinancialRiskInput {
        cash_100_balance_try: req
            .cash_100_balance_try
            .unwrap_or_else(|| sum_signed_debit_balance(tb_rows, "100")),
        partner_131_balance_try: req
            .partner_131_balance_try
            .unwrap_or_else(|| sum_signed_debit_balance(tb_rows, "131")),
        bank_102_balance_try: req
            .bank_102_balance_try
            .unwrap_or_else(|| sum_signed_debit_balance(tb_rows, "102")),
        carried_vat_190_try: req
            .carried_vat_190_try
            .unwrap_or_else(|| sum_signed_debit_balance(tb_rows, "190")),
        monthly_sales_try: req.monthly_sales_try.unwrap_or_else(|| {
            (sum_signed_credit_balance(tb_rows, "600")
                + sum_signed_credit_balance(tb_rows, "601"))
                .max(Decimal::ZERO)
        }),
        annual_adat_interest_rate: req
            .annual_adat_interest_rate
            .unwrap_or_else(|| Decimal::new(48, 2)),
        days: req.days.unwrap_or(30),
        cash_safe_threshold_try: req
            .cash_safe_threshold_try
            .unwrap_or_else(|| Decimal::new(50_000, 0)),
    };

    let report = analyze_financial_risks(&input);
    Ok(Json(report))
}

fn matches_account_prefix(code: &str, prefix: &str) -> bool {
    let trimmed = code.trim();
    trimmed == prefix
        || trimmed
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('.'))
}

fn sum_signed_debit_balance(rows: &[TrialBalanceRow], prefix: &str) -> Decimal {
    rows.iter()
        .filter(|r| matches_account_prefix(&r.account_code, prefix))
        .fold(Decimal::ZERO, |acc, r| {
            acc + (r.debit_balance_try - r.credit_balance_try)
        })
}

fn sum_signed_credit_balance(rows: &[TrialBalanceRow], prefix: &str) -> Decimal {
    rows.iter()
        .filter(|r| matches_account_prefix(&r.account_code, prefix))
        .fold(Decimal::ZERO, |acc, r| {
            acc + (r.credit_balance_try - r.debit_balance_try)
        })
}

// ---------------------------------------------------------------------------
// 4. What-If Tax Simulator (Passenger Car Purchase & Şahıs vs. Limited)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum TaxSimulatorRequest {
    PassengerCar {
        base_cost_try: Decimal,
        otv_kdv_try: Decimal,
        acquisition_month: u8,
        #[serde(default)]
        corporate_tax_rate: Option<Decimal>,
        #[serde(default)]
        document_date: Option<NaiveDate>,
    },
    SahisVsLtd {
        annual_net_profit_try: Decimal,
        #[serde(default)]
        corporate_tax_rate: Option<Decimal>,
        #[serde(default)]
        dividend_withholding_rate: Option<Decimal>,
    },
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum TaxSimulatorResponse {
    PassengerCar(CarPurchaseSimulation),
    SahisVsLtd(EntityComparisonSimulation),
}

/// `POST /api/v1/companies/{company_id}/analytics/tax-simulator`
pub async fn tax_simulator_route(
    auth: AuthContext,
    State(state): State<AppState>,
    Path(company_id): Path<Uuid>,
    Json(req): Json<TaxSimulatorRequest>,
) -> Result<Json<TaxSimulatorResponse>, ApiError> {
    {
        let store = state.store.read().expect("tenant store lock poisoned");
        ensure_company_in_tenant(&store, auth.tenant_id, company_id)?;
    }

    match req {
        TaxSimulatorRequest::PassengerCar {
            base_cost_try,
            otv_kdv_try,
            acquisition_month,
            corporate_tax_rate,
            document_date,
        } => {
            let doc_date = document_date.unwrap_or_else(|| Utc::now().date_naive());
            let params = state
                .tax_params
                .resolve_for_date(doc_date)
                .map_err(|e| ApiError::BadRequest(format!("tax parameter resolution failed: {e}")))?;

            let sim = simulate_passenger_car_purchase(
                base_cost_try,
                otv_kdv_try,
                acquisition_month,
                corporate_tax_rate.unwrap_or(DEFAULT_STANDARD_KV_RATE),
                params,
            );
            Ok(Json(TaxSimulatorResponse::PassengerCar(sim)))
        }
        TaxSimulatorRequest::SahisVsLtd {
            annual_net_profit_try,
            corporate_tax_rate,
            dividend_withholding_rate,
        } => {
            let sim = simulate_sahis_vs_ltd(
                annual_net_profit_try,
                corporate_tax_rate.unwrap_or(DEFAULT_STANDARD_KV_RATE),
                dividend_withholding_rate.unwrap_or_else(|| Decimal::new(15, 2)),
            );
            Ok(Json(TaxSimulatorResponse::SahisVsLtd(sim)))
        }
    }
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
