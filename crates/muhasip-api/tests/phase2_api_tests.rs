use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use chrono::{Duration, Utc};
use muhasip_api::auth::Role;
use muhasip_api::build_router;
use muhasip_api::state::AppState;
use muhasip_billing::PlanTier;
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

async fn send_empty(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = builder.body(Body::empty()).expect("valid request");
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

#[tokio::test]
async fn vault_encrypts_at_rest_blocks_intern_and_audits_reveal() {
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

    let today = Utc::now().date_naive();
    let expiring_date = (today + Duration::days(10)).format("%Y-%m-%d").to_string();
    let expired_date = (today - Duration::days(5)).format("%Y-%m-%d").to_string();

    let gib_secret = "GibSifre#2026!";
    let muhur_pin = "849201";

    // Store GİB credential (expiring within 30 days)
    let (status, gib_created) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/vault"),
        Some(&owner_token),
        json!({
            "label": "GİB İnternet Vergi Dairesi",
            "portal_type": "GIB",
            "username": "4810058590",
            "secret": gib_secret,
            "expires_at": expiring_date
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create gib vault: {gib_created}");
    assert_eq!(gib_created["expiry_status"], "expiring_30d");
    assert!(gib_created.get("secret").is_none());
    let gib_entry_id = gib_created["id"].as_str().expect("gib entry id").to_string();

    // Store Mali Mühür PIN (already expired)
    let (status, muhur_created) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/vault"),
        Some(&accountant_token),
        json!({
            "label": "Mali Mühür Sertifika PIN",
            "portal_type": "MALI_MUHUR",
            "username": "sertifika-01",
            "secret": muhur_pin,
            "expires_at": expired_date
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create muhur vault: {muhur_created}");
    assert_eq!(muhur_created["expiry_status"], "expired");

    // Verify at-rest encryption in TenantStore: plaintext MUST NOT appear in ciphertext/nonce
    {
        let store = state.store.read().expect("store lock");
        let entries = store
            .vault_entries
            .get(&(tenant_a, company_id))
            .expect("vault entries present");
        assert_eq!(entries.len(), 2);
        let debug_dump = format!("{:?}", entries);
        assert!(
            !debug_dump.contains(gib_secret),
            "plaintext GİB secret must never be stored in TenantStore"
        );
        assert!(
            !debug_dump.contains(muhur_pin),
            "plaintext Mali Mühür PIN must never be stored in TenantStore"
        );
        assert_ne!(
            entries[0].encrypted_secret.nonce, entries[1].encrypted_secret.nonce,
            "each secret must use a unique random 96-bit nonce"
        );
    }

    // GET /vault returns masked metadata and hides plaintext
    let (status, list_val) = send_empty(
        &app,
        Method::GET,
        &format!("/api/v1/companies/{company_id}/vault"),
        Some(&accountant_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "list vault: {list_val}");
    let list_str = list_val.to_string();
    assert!(!list_str.contains(gib_secret));
    assert!(!list_str.contains(muhur_pin));
    let items = list_val.as_array().expect("vault list array");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["expiry_status"], "expiring_30d");
    assert_eq!(items[0]["days_remaining"], 10);
    assert_eq!(items[1]["expiry_status"], "expired");
    assert_eq!(items[1]["days_remaining"], -5);

    // RBAC: Intern & ClientReadOnly MUST receive 403 Forbidden on all vault routes
    for forbidden_token in [&intern_token, &client_token] {
        let (st_list, _) = send_empty(
            &app,
            Method::GET,
            &format!("/api/v1/companies/{company_id}/vault"),
            Some(forbidden_token),
        )
        .await;
        assert_eq!(st_list, StatusCode::FORBIDDEN);

        let (st_create, _) = send_json(
            &app,
            Method::POST,
            &format!("/api/v1/companies/{company_id}/vault"),
            Some(forbidden_token),
            json!({
                "label": "Blocked",
                "portal_type": "SGK",
                "username": "u",
                "secret": "s"
            }),
        )
        .await;
        assert_eq!(st_create, StatusCode::FORBIDDEN);

        let (st_reveal, _) = send_empty(
            &app,
            Method::POST,
            &format!("/api/v1/companies/{company_id}/vault/{gib_entry_id}/reveal"),
            Some(forbidden_token),
        )
        .await;
        assert_eq!(st_reveal, StatusCode::FORBIDDEN);
    }

    // Tenant isolation: Tenant B receives 404 Not Found
    let (st_other, _) = send_empty(
        &app,
        Method::GET,
        &format!("/api/v1/companies/{company_id}/vault"),
        Some(&other_tenant_token),
    )
    .await;
    assert_eq!(st_other, StatusCode::NOT_FOUND);

    // Accountant calls POST /vault/{id}/reveal -> gets exact decrypted secret + vault.revealed audit log
    let (status, revealed) = send_empty(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/vault/{gib_entry_id}/reveal"),
        Some(&accountant_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "reveal vault: {revealed}");
    assert_eq!(revealed["secret"], gib_secret);

    let (st_audit, audits) = send_empty(
        &app,
        Method::GET,
        "/api/v1/audit-logs",
        Some(&owner_token),
    )
    .await;
    assert_eq!(st_audit, StatusCode::OK);
    let audit_arr = audits.as_array().expect("audit logs array");
    assert!(
        audit_arr
            .iter()
            .any(|a| a["action"] == "vault.revealed" && a["entity_id"] == gib_entry_id),
        "expected vault.revealed audit log entry, got: {audits}"
    );
    assert!(
        !audits.to_string().contains(gib_secret),
        "audit logs must remain strictly non-PII and never contain plaintext secrets"
    );
}

#[tokio::test]
async fn e_notification_computes_5_day_service_and_30_day_deadline() {
    let state = AppState::with_demo_seed();
    let app = build_router(state);
    let token = login(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    let company_id = create_company(&app, &token).await;

    let (status, created) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/e-notifications"),
        Some(&token),
        json!({
            "sender": "KADIKÖY VERGİ DAİRESİ",
            "subject": "KDV İade Eksiklik Yazısı",
            "reference_no": "2026-ETEB-00142",
            "sent_date": "2026-03-01"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create e-notification: {created}");
    assert_eq!(created["sent_date"], "2026-03-01");
    assert_eq!(created["deemed_served_date"], "2026-03-06");
    assert_eq!(created["objection_deadline"], "2026-04-05");
    assert_eq!(created["status"], "unread");

    let (st_list, list) = send_empty(
        &app,
        Method::GET,
        &format!("/api/v1/companies/{company_id}/e-notifications"),
        Some(&token),
    )
    .await;
    assert_eq!(st_list, StatusCode::OK);
    let arr = list.as_array().expect("e-notifications array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["deemed_served_date"], "2026-03-06");
    assert_eq!(arr[0]["objection_deadline"], "2026-04-05");
}

#[tokio::test]
async fn bank_import_creates_daily_vouchers_and_trial_balance_flags_negative_cash() {
    let state = AppState::with_demo_seed();
    let app = build_router(state);
    let token = login(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    let company_id = create_company(&app, &token).await;

    // 2-day bank statement CSV where outflows (8200) exceed inflows (5000),
    // leaving 102.01 with a credit balance of 3200.00 -> triggers NegativeCashOrBankBalance warning.
    let bank_csv = "\
Tarih;Aciklama;Tutar;Yon
2026-03-10;POS Tahsilat;5000,00;C
2026-03-10;EFT Ucreti;200,00;D
2026-03-11;SGK Prim Odemesi;8000,00;D
";

    let req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/companies/{company_id}/bank/import"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header("X-Filename", "garanti_mart.csv")
        .header("X-Bank-Account", "102.01")
        .body(Body::from(bank_csv))
        .expect("valid request");
    let resp = app.clone().oneshot(req).await.expect("router response");
    assert_eq!(resp.status(), StatusCode::CREATED);
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let import_res: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(import_res["transactions_parsed"], 3);
    assert_eq!(import_res["vouchers_created"], 2);

    // Fetch vouchers and approve both daily bank vouchers
    let (st_v, vouchers_val) = send_empty(
        &app,
        Method::GET,
        &format!("/api/v1/companies/{company_id}/vouchers"),
        Some(&token),
    )
    .await;
    assert_eq!(st_v, StatusCode::OK);
    let vouchers = vouchers_val.as_array().expect("vouchers array");
    assert_eq!(vouchers.len(), 2);

    for v in vouchers {
        let vid = v["id"].as_str().expect("voucher id");
        let (st_app, _) = send_empty(
            &app,
            Method::POST,
            &format!("/api/v1/companies/{company_id}/vouchers/{vid}/approve"),
            Some(&token),
        )
        .await;
        assert_eq!(st_app, StatusCode::OK);
    }

    // GET /trial-balance returns balanced Mizan + NegativeCashOrBankBalance warning on 102.01
    let (st_tb, tb) = send_empty(
        &app,
        Method::GET,
        &format!("/api/v1/companies/{company_id}/trial-balance"),
        Some(&token),
    )
    .await;
    assert_eq!(st_tb, StatusCode::OK, "trial balance: {tb}");
    assert_eq!(tb["is_balanced"], true);
    assert_eq!(json_dec(&tb["grand_debit_try"]), json_dec(&tb["grand_credit_try"]));
    assert_eq!(json_dec(&tb["grand_debit_try"]), dec("13200.00"));

    let warnings = tb["warnings"].as_array().expect("warnings array");
    assert!(
        warnings
            .iter()
            .any(|w| w["code"] == "NegativeCashOrBankBalance" && w["account_code"] == "102.01"),
        "expected NegativeCashOrBankBalance warning for 102.01, got: {tb}"
    );
}

#[tokio::test]
async fn corporate_tax_endpoint_computes_fgk_and_asgari_kv() {
    let state = AppState::with_demo_seed();
    let app = build_router(state);
    let token = login(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    let company_id = create_company(&app, &token).await;

    let (status, res) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{company_id}/tax/corporate-calc"),
        Some(&token),
        json!({
            "equity_try": "1000000",
            "foreign_liabilities_try": "3000000",
            "total_financing_expenses_try": "600000",
            "commercial_profit_try": "500000",
            "kkeg_try": "10000",
            "exemptions_and_deductions_try": "0",
            "prior_year_losses_try": "450000",
            "asgari_kv_exempt_deductions_try": "0",
            "export_profit_try": "50000",
            "manufacturing_profit_try": "0"
        }),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "corporate tax calc: {res}");

    // FGK: excess = 2,000,000, ratio = 2/3, restricted_base = 400,000.00, fgk_kkeg = 40,000.00
    assert_eq!(json_dec(&res["fgk"]["excess_liabilities_try"]), dec("2000000.00"));
    assert_eq!(json_dec(&res["fgk"]["restricted_base_try"]), dec("400000.00"));
    assert_eq!(json_dec(&res["fgk"]["fgk_kkeg_try"]), dec("40000.00"));
    assert_eq!(json_dec(&res["total_kkeg_try"]), dec("50000.00"));

    // Corporate Tax: regular base = 100,000 (50k export @20% = 10,000 + 50k general @25% = 12,500 -> 22,500)
    // Asgari KV: base = 550,000 @10% = 55,000 -> triggered!
    let ct = &res["corporate_tax"];
    assert_eq!(json_dec(&ct["regular_tax_base_try"]), dec("100000.00"));
    assert_eq!(json_dec(&ct["export_kv_try"]), dec("10000.00"));
    assert_eq!(json_dec(&ct["general_kv_try"]), dec("12500.00"));
    assert_eq!(json_dec(&ct["calculated_regular_kv_try"]), dec("22500.00"));
    assert_eq!(json_dec(&ct["asgari_tax_base_try"]), dec("550000.00"));
    assert_eq!(json_dec(&ct["asgari_kv_try"]), dec("55000.00"));
    assert_eq!(ct["asgari_kv_triggered"], true);
    assert_eq!(json_dec(&ct["final_kv_payable_try"]), dec("55000.00"));
}
