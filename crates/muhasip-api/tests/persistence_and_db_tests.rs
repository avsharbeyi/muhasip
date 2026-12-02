use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::NaiveDate;
use muhasip_api::db::TenantDb;
use muhasip_api::{build_router, AppState, InMemoryStorage};
use muhasip_domain::{
    BookType, CompanyProfile, EntityType, FleetType, KkegExpensePolicy, Vkn,
};
use muhasip_ledger::{ApprovalStatus, JournalEntry, JournalLine};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

async fn login_demo(app: &axum::Router) -> String {
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": "smmm@ofis.com.tr",
                "password": "muhasip2026"
            })
            .to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let val: Value = serde_json::from_slice(&body).unwrap();
    val["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn local_state_snapshot_persists_companies_vouchers_and_vault_across_restart() {
    let temp_dir = std::env::temp_dir().join(format!("muhasip-state-test-{}", Uuid::new_v4()));
    let state_path = temp_dir.join("state.json");

    // 1. Boot initial AppState backed by temp state.json
    let state1 = AppState::load_or_seed_from_file(&state_path, Arc::new(InMemoryStorage::new()))
        .expect("initial load_or_seed_from_file should succeed");
    let app1 = build_router(state1.clone());
    let token = login_demo(&app1).await;

    // 2. Create a company, a vault entry, and a balanced voucher
    let demo_tenant_id = Uuid::from_u128(0x00000000_0000_4000_8000_000000000001);
    let company_id = Uuid::new_v4();
    let voucher_id = Uuid::new_v4();
    let doc_id = Uuid::new_v4();
    {
        let mut store = state1.store.write().unwrap();
        store.companies.insert(
            company_id,
            muhasip_api::CompanyRecord {
                id: company_id,
                tenant_id: demo_tenant_id,
                title: "Persist Test A.S.".to_string(),
                tax_office: "Kadikoy".to_string(),
                tax_year: Some(2026),
                profile: CompanyProfile {
                    vkn: Some(Vkn::parse("6490039946").expect("valid VKN")),
                    tckn: None,
                    sgk_workplace_nos: vec![],
                    primary_nace: "62.01.01".to_string(),
                    secondary_naces: vec![],
                    book_type: BookType::Bilanco,
                    entity_type: EntityType::Ltd,
                    is_edefter_subject: true,
                    fleet_type: FleetType::None,
                    is_passenger_car_cap_exempt: false,
                    kkeg_policy: KkegExpensePolicy::SubAccount689,
                },
            },
        );

        let entry = JournalEntry {
            id: voucher_id,
            document_id: doc_id,
            document_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
            posting_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
            entry_version: 1,
            approval_status: ApprovalStatus::Draft,
            description: "Persist test voucher".to_string(),
            lines: vec![
                JournalLine {
                    account_code: "770.01".to_string(),
                    description: "Ofis gideri".to_string(),
                    debit_try: Decimal::new(100000, 2),
                    credit_try: Decimal::ZERO,
                    orig_currency: None,
                    orig_amount: None,
                    fx_rate: None,
                    is_memo_account: false,
                },
                JournalLine {
                    account_code: "320.01".to_string(),
                    description: "Satici".to_string(),
                    debit_try: Decimal::ZERO,
                    credit_try: Decimal::new(100000, 2),
                    orig_currency: None,
                    orig_amount: None,
                    fx_rate: None,
                    is_memo_account: false,
                },
            ],
        };
        store
            .vouchers
            .entry((demo_tenant_id, company_id))
            .or_default()
            .push(entry);
    }

    // Create vault entry via HTTP API so AES-256-GCM encryption + audit log + middleware persistence are exercised
    let create_vault_req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/companies/{company_id}/vault"))
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "label": "GIB Internet VD",
                "portal_type": "gib_ivd",
                "username": "6490039946",
                "secret": "TopSecretGib#2026!"
            })
            .to_string(),
        ))
        .unwrap();
    let create_vault_resp = app1.clone().oneshot(create_vault_req).await.unwrap();
    assert_eq!(create_vault_resp.status(), StatusCode::CREATED);
    let vault_body = axum::body::to_bytes(create_vault_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let vault_json: Value = serde_json::from_slice(&vault_body).unwrap();
    let vault_entry_id = vault_json["id"].as_str().unwrap().to_string();

    // Explicitly persist snapshot (also verifies atomic overwrite of existing state.json)
    state1
        .persist_snapshot()
        .expect("persist_snapshot should succeed");
    assert!(state_path.is_file(), "state.json should exist on disk");

    // Verify plaintext secret is NOT stored in state.json
    let raw_json = std::fs::read_to_string(&state_path).expect("read state.json");
    assert!(
        !raw_json.contains("TopSecretGib#2026!"),
        "vault secret must remain AES-256-GCM encrypted in state.json"
    );

    // 3. Simulate full process restart: brand-new AppState loaded from state.json
    let state2 = AppState::load_or_seed_from_file(&state_path, Arc::new(InMemoryStorage::new()))
        .expect("restart load_or_seed_from_file should succeed");
    let app2 = build_router(state2.clone());
    let token2 = login_demo(&app2).await;

    // Assert company restored
    {
        let store2 = state2.store.read().unwrap();
        let company = store2
            .companies
            .get(&company_id)
            .expect("company must be restored across restart");
        assert_eq!(company.title, "Persist Test A.S.");
        assert_eq!(
            company.profile.vkn.as_ref().map(|v| v.as_str()),
            Some("6490039946")
        );

        // Assert voucher restored
        let vouchers = store2
            .vouchers
            .get(&(demo_tenant_id, company_id))
            .expect("vouchers must be restored across restart");
        assert_eq!(vouchers.len(), 1);
        assert_eq!(vouchers[0].id, voucher_id);
        assert_eq!(vouchers[0].description, "Persist test voucher");
    }

    // Assert vault entry restored AND still decryptable via reveal endpoint!
    let reveal_req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/companies/{company_id}/vault/{vault_entry_id}/reveal"
        ))
        .header("authorization", format!("Bearer {token2}"))
        .body(Body::empty())
        .unwrap();
    let reveal_resp = app2.clone().oneshot(reveal_req).await.unwrap();
    assert_eq!(reveal_resp.status(), StatusCode::OK);
    let reveal_body = axum::body::to_bytes(reveal_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let reveal_json: Value = serde_json::from_slice(&reveal_body).unwrap();
    assert_eq!(reveal_json["secret"].as_str(), Some("TopSecretGib#2026!"));

    // Cleanup temp directory
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn tenant_db_sql_queries_use_set_config_and_skip_locked() {
    assert_eq!(
        TenantDb::TENANT_RLS_SQL,
        "SELECT set_config('app.current_tenant_id', $1, true)"
    );
    assert!(
        TenantDb::JOB_LEASE_SQL.contains("FOR UPDATE SKIP LOCKED"),
        "JOB_LEASE_SQL must use FOR UPDATE SKIP LOCKED, got: {}",
        TenantDb::JOB_LEASE_SQL
    );
    assert!(
        TenantDb::JOB_LEASE_SQL.contains("attempt_count < 5"),
        "JOB_LEASE_SQL must bound attempt_count < 5 to prevent poison-pill loops, got: {}",
        TenantDb::JOB_LEASE_SQL
    );
}
