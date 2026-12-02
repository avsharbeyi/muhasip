use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use chrono::NaiveDate;
use muhasip_api::auth::Role;
use muhasip_api::build_router;
use muhasip_api::state::AppState;
use muhasip_billing::PlanTier;
use muhasip_ledger::{ApprovalStatus, JournalEntry, JournalLine, OpeningBalance};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use std::str::FromStr;
use tower::ServiceExt;
use uuid::Uuid;

const SAMPLE_VERGI_LEVHASI: &str = "\
VERGİ LEVHASI
VERGİ DAİRESİ: KADIKÖY VERGİ DAİRESİ
VERGİ KİMLİK NO: 4810058590
TİCARET UNVANI: MUHASİP BİLİŞİM LTD. ŞTİ.
TAKVİM YILI: 2026
ANA FAALİYET KODU VE ADI: 62.01.01 Bilgisayar programlama faaliyetleri
";

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = builder
        .body(Body::from(body.to_string()))
        .expect("valid request");
    let resp = app.clone().oneshot(req).await.expect("router response");
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("response body bytes");
    let json_val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::String(
            String::from_utf8_lossy(&bytes).into_owned(),
        ))
    };
    (status, json_val)
}

async fn send_raw(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = match body {
        Some(v) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .expect("valid request"),
        None => builder.body(Body::empty()).expect("valid request"),
    };
    let resp = app.clone().oneshot(req).await.expect("router response");
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("response body bytes")
        .to_vec();
    (status, headers, bytes)
}

async fn login(app: &axum::Router, email: &str, password: &str) -> String {
    let (status, body) = send_json(
        app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        json!({ "email": email, "password": password }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login failed: {body}");
    body["token"].as_str().expect("jwt token").to_string()
}

async fn create_company(app: &axum::Router, token: &str) -> Uuid {
    let (status, body) = send_json(
        app,
        Method::POST,
        "/api/v1/companies/from-vergi-levhasi",
        Some(token),
        json!({ "text": SAMPLE_VERGI_LEVHASI }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create company failed: {body}");
    Uuid::parse_str(body["id"].as_str().expect("company id")).expect("valid uuid")
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal")
}

fn json_dec(v: &Value) -> Decimal {
    if let Some(s) = v.as_str() {
        dec(s)
    } else {
        dec(&v.to_string())
    }
}

fn make_line(
    account_code: &str,
    debit_try: Decimal,
    credit_try: Decimal,
    description: &str,
) -> JournalLine {
    JournalLine {
        account_code: account_code.to_string(),
        description: description.to_string(),
        debit_try,
        credit_try,
        orig_currency: None,
        orig_amount: None,
        fx_rate: None,
        is_memo_account: false,
    }
}

fn make_voucher(
    date: NaiveDate,
    description: &str,
    status: ApprovalStatus,
    lines: Vec<JournalLine>,
) -> JournalEntry {
    JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        posting_date: date,
        document_date: date,
        entry_version: 1,
        description: description.to_string(),
        lines,
        approval_status: status,
    }
}

#[tokio::test]
async fn kdv_iade_export_indirilecek_and_yuklenilen_enforces_rbac_tenant_and_audits() {
    let state = AppState::with_demo_seed();
    let tenant_a = state.register_tenant("Ofis A", PlanTier::Ofis30);
    let tenant_b = state.register_tenant("Ofis B", PlanTier::Ofis30);

    state.register_user(tenant_a, "owner@a.tr", "pass123", Role::OfficeOwner);
    state.register_user(tenant_a, "smmm@a.tr", "pass123", Role::Accountant);
    state.register_user(tenant_a, "stajyer@a.tr", "pass123", Role::Intern);
    state.register_user(tenant_a, "mukellef@a.tr", "pass123", Role::ClientReadOnly);
    state.register_user(tenant_b, "owner@b.tr", "pass123", Role::OfficeOwner);

    let app = build_router(state.clone());

    let owner_token = login(&app, "owner@a.tr", "pass123").await;
    let accountant_token = login(&app, "smmm@a.tr", "pass123").await;
    let intern_token = login(&app, "stajyer@a.tr", "pass123").await;
    let client_token = login(&app, "mukellef@a.tr", "pass123").await;
    let other_tenant_token = login(&app, "owner@b.tr", "pass123").await;

    let company_id = create_company(&app, &owner_token).await;

    // Seed vouchers: 1 approved regular 191.20, 1 approved pending KDV-2 191.90, 1 draft 191.20
    let date = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
    let approved_regular = make_voucher(
        date,
        "ABC Yazılım A.Ş. 1234567890 Lisans Faturası",
        ApprovalStatus::Approved,
        vec![
            make_line("770.01", dec("10000.00"), Decimal::ZERO, "Yazılım Lisans"),
            make_line("191.20", dec("2000.00"), Decimal::ZERO, "İndirilecek KDV %20"),
            make_line("320.01", Decimal::ZERO, dec("12000.00"), "ABC Yazılım A.Ş. 1234567890"),
        ],
    );
    let approved_pending_kdv2 = make_voucher(
        date,
        "Tevkifatlı Hizmet Faturası",
        ApprovalStatus::Approved,
        vec![
            make_line("770.02", dec("5000.00"), Decimal::ZERO, "Danışmanlık"),
            make_line("191.90", dec("500.00"), Decimal::ZERO, "Ödemeye Bağlı KDV-2"),
            make_line("360.02", Decimal::ZERO, dec("500.00"), "Ödenecek KDV-2"),
            make_line("320.02", Decimal::ZERO, dec("5000.00"), "Satıcı"),
        ],
    );
    let draft_voucher = make_voucher(
        date,
        "Taslak Fatura",
        ApprovalStatus::Draft,
        vec![
            make_line("191.20", dec("999.00"), Decimal::ZERO, "Taslak KDV"),
            make_line("320.03", Decimal::ZERO, dec("999.00"), "Satıcı"),
        ],
    );

    {
        let mut store = state.store.write().expect("store lock");
        store.vouchers.insert(
            (tenant_a, company_id),
            vec![approved_regular, approved_pending_kdv2, draft_voucher],
        );
    }

    // RBAC: Intern and ClientReadOnly receive 403 Forbidden
    for forbidden_token in [&intern_token, &client_token] {
        let (st, _, _) = send_raw(
            &app,
            Method::POST,
            &format!("/api/v1/companies/{company_id}/exports/kdv-iade?kind=indirilecek"),
            Some(forbidden_token),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
    }

    // Tenant isolation: Tenant B receives 404 Not Found
    let (st_other, _, _) = send_raw(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/exports/kdv-iade?kind=indirilecek"),
        Some(&other_tenant_token),
        None,
    )
    .await;
    assert_eq!(st_other, StatusCode::NOT_FOUND);

    // Invalid kind returns 400 Bad Request
    let (st_bad, _, _) = send_raw(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/exports/kdv-iade?kind=unknown"),
        Some(&owner_token),
        None,
    )
    .await;
    assert_eq!(st_bad, StatusCode::BAD_REQUEST);

    // Indirilecek KDV XLSX export succeeds for OfficeOwner
    let (st_ind, headers_ind, bytes_ind) = send_raw(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/exports/kdv-iade?kind=indirilecek"),
        Some(&owner_token),
        None,
    )
    .await;
    assert_eq!(st_ind, StatusCode::OK);
    assert!(
        bytes_ind.starts_with(b"PK\x03\x04"),
        "indirilecek export must be a valid PK ZIP/XLSX workbook"
    );
    let ct_ind = headers_ind
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(ct_ind.contains("spreadsheetml.sheet"));
    let disp_ind = headers_ind
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(disp_ind.contains("attachment") && disp_ind.contains(".xlsx"));
    // Only the 1 approved regular 191.20 voucher row should be exported (191.90 & Draft excluded)
    assert_eq!(
        headers_ind
            .get("x-kdv-iade-row-count")
            .and_then(|v| v.to_str().ok()),
        Some("1")
    );

    // Yuklenilen KDV XLSX export with explicit rows succeeds for Accountant
    let (st_yuk, headers_yuk, bytes_yuk) = send_raw(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/exports/kdv-iade?kind=yuklenilen"),
        Some(&accountant_token),
        Some(json!({
            "export_sales_try": "100000.00",
            "max_vat_rate": "0.20",
            "rows": [
                {
                    "invoice_date": "2026-03-10",
                    "invoice_no": "FAT2026000001",
                    "seller_title": "Hammadde A.Ş.",
                    "seller_vkn": "1234567890",
                    "item_description": "Çelik Profil",
                    "net_amount_try": "50000.00",
                    "total_vat_try": "10000.00",
                    "loaded_vat_try": "8000.00",
                    "period": "2026-03"
                }
            ]
        })),
    )
    .await;
    assert_eq!(st_yuk, StatusCode::OK);
    assert!(
        bytes_yuk.starts_with(b"PK\x03\x04"),
        "yuklenilen export must be a valid PK ZIP/XLSX workbook"
    );
    let disp_yuk = headers_yuk
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(disp_yuk.contains("attachment") && disp_yuk.contains(".xlsx"));

    // Yuklenilen KDV XLSX export without explicit rows auto-builds from approved vouchers
    let (st_yuk_auto, _, bytes_yuk_auto) = send_raw(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/exports/kdv-iade?kind=yuklenilen"),
        Some(&owner_token),
        Some(json!({
            "export_sales_try": "50000.00",
            "max_vat_rate": "0.20"
        })),
    )
    .await;
    assert_eq!(st_yuk_auto, StatusCode::OK);
    assert!(bytes_yuk_auto.starts_with(b"PK\x03\x04"));

    // Verify audit logs recorded both KDV İade export actions
    let store = state.store.read().expect("store lock");
    let logs = store.audit_logs.get(&tenant_a).expect("audit logs");
    assert!(logs
        .iter()
        .any(|l| l.action == "export.kdv_iade_indirilecek" && l.entity_id == company_id));
    assert!(logs
        .iter()
        .any(|l| l.action == "export.kdv_iade_yuklenilen" && l.entity_id == company_id));
}

#[tokio::test]
async fn sgk_incentives_route_computes_5510_and_6111_with_tenant_isolation() {
    let state = AppState::with_demo_seed();
    let tenant_a = state.register_tenant("Ofis A", PlanTier::Ofis30);
    let tenant_b = state.register_tenant("Ofis B", PlanTier::Ofis30);

    state.register_user(tenant_a, "owner@a.tr", "pass123", Role::OfficeOwner);
    state.register_user(tenant_b, "owner@b.tr", "pass123", Role::OfficeOwner);

    let app = build_router(state);
    let owner_token = login(&app, "owner@a.tr", "pass123").await;
    let other_token = login(&app, "owner@b.tr", "pass123").await;
    let company_id = create_company(&app, &owner_token).await;

    let payload = json!({
        "employees": [
            {
                "full_name": "Ahmet Yılmaz",
                "gross_wage_try": "40000.00",
                "is_manufacturing_sector": true,
                "is_additional_hire_6111": false,
                "is_young_or_female": false
            },
            {
                "full_name": "Mehmet Kaya",
                "gross_wage_try": "50000.00",
                "is_manufacturing_sector": false,
                "is_additional_hire_6111": false,
                "is_young_or_female": false
            },
            {
                "full_name": "Ayşe Demir",
                "gross_wage_try": "30000.00",
                "is_manufacturing_sector": false,
                "is_additional_hire_6111": true,
                "is_young_or_female": true
            }
        ]
    });

    // Cross-tenant 404
    let (st_other, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/analytics/sgk-incentives"),
        Some(&other_token),
        payload.clone(),
    )
    .await;
    assert_eq!(st_other, StatusCode::NOT_FOUND);

    // Valid tenant 200 OK
    let (st, body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/analytics/sgk-incentives"),
        Some(&owner_token),
        payload,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "sgk incentives failed: {body}");
    assert_eq!(body["employee_count"], 3);
    // 40k * 5% = 2000; 50k * 4% = 2000; 30k * 15.5% = 4650 => total monthly = 8650
    assert_eq!(json_dec(&body["total_monthly_savings_try"]), dec("8650.00"));
    assert_eq!(json_dec(&body["total_annual_savings_try"]), dec("103800.00"));

    let recs = body["recommendations"].as_array().expect("recommendations");
    assert_eq!(recs[0]["recommended_law"], "5510");
    assert_eq!(json_dec(&recs[0]["monthly_savings_try"]), dec("2000.00"));
    assert_eq!(recs[1]["recommended_law"], "5510");
    assert_eq!(json_dec(&recs[1]["monthly_savings_try"]), dec("2000.00"));
    assert_eq!(recs[2]["recommended_law"], "6111");
    assert_eq!(json_dec(&recs[2]["monthly_savings_try"]), dec("4650.00"));
}

#[tokio::test]
async fn risk_adat_route_pulls_live_trial_balance_and_honors_overrides() {
    let state = AppState::with_demo_seed();
    let tenant_a = state.register_tenant("Ofis A", PlanTier::Ofis30);
    let tenant_b = state.register_tenant("Ofis B", PlanTier::Ofis30);

    state.register_user(tenant_a, "owner@a.tr", "pass123", Role::OfficeOwner);
    state.register_user(tenant_b, "owner@b.tr", "pass123", Role::OfficeOwner);

    let app = build_router(state.clone());
    let owner_token = login(&app, "owner@a.tr", "pass123").await;
    let other_token = login(&app, "owner@b.tr", "pass123").await;
    let company_id = create_company(&app, &owner_token).await;

    // Seed live trial balance via opening balances:
    // 100.01 Kasa = 250,000 debit
    // 131.01 Ortaklar = 100,000 debit
    // 102.01 Banka = 5,000 credit (negative bank!)
    // 190.01 Devreden KDV = 80,000 debit
    // 600.01 Yurtiçi Satışlar = 100,000 credit
    {
        let mut store = state.store.write().expect("store lock");
        store.opening_balances.insert(
            (tenant_a, company_id),
            vec![
                OpeningBalance {
                    account_code: "100.01".to_string(),
                    debit_try: dec("250000.00"),
                    credit_try: Decimal::ZERO,
                },
                OpeningBalance {
                    account_code: "131.01".to_string(),
                    debit_try: dec("100000.00"),
                    credit_try: Decimal::ZERO,
                },
                OpeningBalance {
                    account_code: "102.01".to_string(),
                    debit_try: Decimal::ZERO,
                    credit_try: dec("5000.00"),
                },
                OpeningBalance {
                    account_code: "190.01".to_string(),
                    debit_try: dec("80000.00"),
                    credit_try: Decimal::ZERO,
                },
                OpeningBalance {
                    account_code: "600.01".to_string(),
                    debit_try: Decimal::ZERO,
                    credit_try: dec("100000.00"),
                },
            ],
        );
    }

    // Cross-tenant 404
    let (st_other, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/analytics/risk-adat"),
        Some(&other_token),
        json!({}),
    )
    .await;
    assert_eq!(st_other, StatusCode::NOT_FOUND);

    // Live Trial Balance pull (balances omitted from request)
    let (st, body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/analytics/risk-adat"),
        Some(&owner_token),
        json!({
            "annual_adat_interest_rate": "0.48",
            "days": 30,
            "cash_safe_threshold_try": "50000.00"
        }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "risk-adat failed: {body}");
    // excess_cash = 250,000 - 50,000 = 200,000; partner_131 = 100,000 => principal = 300,000
    assert_eq!(json_dec(&body["adat_principal_try"]), dec("300000.00"));
    assert!(json_dec(&body["estimated_adat_interest_try"]) > Decimal::ZERO);
    assert!(json_dec(&body["estimated_adat_vat_try"]) > Decimal::ZERO);

    let alert_codes: Vec<&str> = body["alerts"]
        .as_array()
        .expect("alerts array")
        .iter()
        .filter_map(|a| a["code"].as_str())
        .collect();
    assert!(alert_codes.contains(&"KASA_100_EXCESS"));
    assert!(alert_codes.contains(&"ORTAKLAR_131_ADAT"));
    assert!(alert_codes.contains(&"BANKA_102_NEGATIVE"));
    assert!(alert_codes.contains(&"DEVREDEN_KDV_190_HIGH"));

    // Explicit override: negative cash triggers KASA_100_NEGATIVE
    let (st_ov, body_ov) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/analytics/risk-adat"),
        Some(&owner_token),
        json!({
            "cash_100_balance_try": "-2500.00",
            "partner_131_balance_try": "0.00",
            "bank_102_balance_try": "10000.00",
            "carried_vat_190_try": "0.00",
            "monthly_sales_try": "100000.00",
            "annual_adat_interest_rate": "0.48",
            "days": 30,
            "cash_safe_threshold_try": "50000.00"
        }),
    )
    .await;
    assert_eq!(st_ov, StatusCode::OK);
    assert_eq!(json_dec(&body_ov["adat_principal_try"]), Decimal::ZERO);
    let ov_codes: Vec<&str> = body_ov["alerts"]
        .as_array()
        .expect("alerts")
        .iter()
        .filter_map(|a| a["code"].as_str())
        .collect();
    assert!(ov_codes.contains(&"KASA_100_NEGATIVE"));
}

#[tokio::test]
async fn tax_simulator_route_supports_passenger_car_and_sahis_vs_ltd() {
    let state = AppState::with_demo_seed();
    let tenant_a = state.register_tenant("Ofis A", PlanTier::Ofis30);
    let tenant_b = state.register_tenant("Ofis B", PlanTier::Ofis30);

    state.register_user(tenant_a, "owner@a.tr", "pass123", Role::OfficeOwner);
    state.register_user(tenant_b, "owner@b.tr", "pass123", Role::OfficeOwner);

    let app = build_router(state);
    let owner_token = login(&app, "owner@a.tr", "pass123").await;
    let other_token = login(&app, "owner@b.tr", "pass123").await;
    let company_id = create_company(&app, &owner_token).await;

    // Cross-tenant 404
    let (st_other, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/analytics/tax-simulator"),
        Some(&other_token),
        json!({
            "mode": "sahis_vs_ltd",
            "annual_net_profit_try": "1000000.00"
        }),
    )
    .await;
    assert_eq!(st_other, StatusCode::NOT_FOUND);

    // Mode 1: passenger_car
    let (st_car, car_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/analytics/tax-simulator"),
        Some(&owner_token),
        json!({
            "mode": "passenger_car",
            "base_cost_try": "1500000.00",
            "otv_kdv_try": "1200000.00",
            "acquisition_month": 3,
            "corporate_tax_rate": "0.25",
            "document_date": "2026-03-15"
        }),
    )
    .await;
    assert_eq!(st_car, StatusCode::OK, "passenger_car failed: {car_body}");
    assert_eq!(car_body["acquisition_month"], 3);
    assert_eq!(car_body["year1_months"], 10);
    assert_eq!(car_body["recommended_option"], "ExpenseUpToCap");
    assert!(
        json_dec(&car_body["expense_up_to_cap"]["year1_tax_shield_try"])
            > json_dec(&car_body["capitalize_to_254"]["year1_tax_shield_try"])
    );

    // Mode 2: sahis_vs_ltd
    let (st_ent, ent_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/analytics/tax-simulator"),
        Some(&owner_token),
        json!({
            "mode": "sahis_vs_ltd",
            "annual_net_profit_try": "2000000.00",
            "corporate_tax_rate": "0.25",
            "dividend_withholding_rate": "0.15"
        }),
    )
    .await;
    assert_eq!(st_ent, StatusCode::OK, "sahis_vs_ltd failed: {ent_body}");
    assert_eq!(json_dec(&ent_body["annual_net_profit_try"]), dec("2000000.00"));
    assert_eq!(json_dec(&ent_body["ltd_corporate_tax_try"]), dec("500000.00"));
    assert_eq!(
        json_dec(&ent_body["ltd_dividend_withholding_try"]),
        dec("225000.00")
    );
    assert_eq!(json_dec(&ent_body["ltd_total_tax_try"]), dec("725000.00"));
    assert!(ent_body["recommended_entity"].as_str().is_some());
}
