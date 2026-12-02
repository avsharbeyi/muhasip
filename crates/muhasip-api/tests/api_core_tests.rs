use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use muhasip_api::auth::Role;
use muhasip_api::build_router;
use muhasip_api::state::AppState;
use muhasip_api::storage::{LocalFsStorage, ObjectStorage};
use muhasip_billing::PlanTier;
use serde_json::{json, Value};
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

async fn body_to_json(resp: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("read response body");
    serde_json::from_slice(&bytes).expect("parse response JSON")
}

async fn login_as(app: &axum::Router, email: &str, password: &str) -> (String, Uuid, String) {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "email": email, "password": password }).to_string(),
        ))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK, "login should succeed");
    let json = body_to_json(resp).await;
    let token = json["token"].as_str().unwrap().to_string();
    let tenant_id = Uuid::parse_str(json["tenant_id"].as_str().unwrap()).unwrap();
    let role = json["role"].as_str().unwrap().to_string();
    (token, tenant_id, role)
}

#[tokio::test]
async fn health_and_login_issue_valid_jwt() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());

    // 1. Health endpoint
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_to_json(resp).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["service"], "muhasip-api");

    // 2. Bad credentials -> 401
    let bad_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "email": "smmm@ofis.com.tr", "password": "wrong" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_resp.status(), StatusCode::UNAUTHORIZED);

    // 3. Seeded demo credentials -> valid JWT
    let (token, tenant_id, role) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    assert_eq!(role, "OfficeOwner");

    let claims = state
        .jwt
        .verify_token(&token)
        .expect("issued token must verify");
    assert_eq!(claims.tenant_id, tenant_id);
    assert_eq!(claims.role, Role::OfficeOwner);
}

#[tokio::test]
async fn create_company_from_vergi_levhasi_and_import_luca_csv() {
    let state = AppState::with_demo_seed();
    let app = build_router(state);
    let (token, _, _) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;

    // 1. Create company from Vergi Levhasi text
    let create_req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/companies/from-vergi-levhasi")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "text": SAMPLE_VERGI_LEVHASI }).to_string()))
        .unwrap();

    let create_resp = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_resp.status(), StatusCode::CREATED);
    let created = body_to_json(create_resp).await;
    let company_id = created["id"].as_str().unwrap().to_string();
    assert_eq!(created["title"], "MUHASİP BİLİŞİM LTD. ŞTİ.");
    assert_eq!(created["profile"]["vkn"], "4810058590");
    assert_eq!(created["profile"]["primary_nace"], "62.01.01");

    // 2. List companies includes newly created company
    let list_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/companies")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let companies = body_to_json(list_resp).await;
    assert_eq!(companies.as_array().unwrap().len(), 1);
    assert_eq!(companies[0]["id"], company_id);

    // 3. Import CP1254-encoded Luca account plan CSV ("KOD;AD;\n100.01;KASA TL;\n120.01.001;MÜŞTERİ A.Ş.;")
    let cp1254_csv: Vec<u8> = b"KOD;AD;\r\n100.01;KASA TL;\r\n120.01.001;M\xdc\xdeTER\xdd A.\xde.;\r\n".to_vec();
    let import_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/companies/{company_id}/accounts/import-luca"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "text/csv")
        .body(Body::from(cp1254_csv))
        .unwrap();

    let import_resp = app.clone().oneshot(import_req).await.unwrap();
    assert_eq!(import_resp.status(), StatusCode::OK);
    let import_json = body_to_json(import_resp).await;
    assert_eq!(import_json["imported_count"], 2);

    // 4. Fetch accounts for the company
    let accounts_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/companies/{company_id}/accounts"))
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(accounts_resp.status(), StatusCode::OK);
    let accounts = body_to_json(accounts_resp).await;
    let arr = accounts.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["account_code"], "100.01");
    assert_eq!(arr[1]["name"], "MÜŞTERİ A.Ş.");
}

#[tokio::test]
async fn tenant_isolation_blocks_cross_tenant_company_access() {
    let state = AppState::with_demo_seed();

    // Register Tenant B + its OfficeOwner user
    let tenant_b_id = state.register_tenant("Ofis B", PlanTier::Ofis30);
    state.register_user(tenant_b_id, "owner@ofis-b.com.tr", "secretB", Role::OfficeOwner);

    let app = build_router(state);

    // Tenant A logs in and creates a company
    let (token_a, _, _) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    let create_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/companies/from-vergi-levhasi")
                .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "text": SAMPLE_VERGI_LEVHASI }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_resp.status(), StatusCode::CREATED);
    let company_a_id = body_to_json(create_resp).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    // Tenant B logs in
    let (token_b, _, _) = login_as(&app, "owner@ofis-b.com.tr", "secretB").await;

    // Tenant B lists companies -> must be empty
    let list_b_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/companies")
                .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_b_resp.status(), StatusCode::OK);
    assert_eq!(body_to_json(list_b_resp).await.as_array().unwrap().len(), 0);

    // Tenant B requests Tenant A's company accounts -> 404 Not Found
    let cross_get_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/companies/{company_a_id}/accounts"))
                .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cross_get_resp.status(), StatusCode::NOT_FOUND);

    // Tenant B attempts to import Luca CSV into Tenant A's company -> 404 Not Found
    let cross_import_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_a_id}/accounts/import-luca"))
                .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
                .body(Body::from("KOD;AD;\n100.01;KASA;\n"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cross_import_resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn rbac_blocks_client_readonly_from_creating_company() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());

    let (owner_token, tenant_id, _) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;

    // Register a ClientReadOnly user under the same tenant
    state.register_user(
        tenant_id,
        "mukellef@firma.com.tr",
        "readonly123",
        Role::ClientReadOnly,
    );
    let (readonly_token, _, role) = login_as(&app, "mukellef@firma.com.tr", "readonly123").await;
    assert_eq!(role, "ClientReadOnly");

    // ClientReadOnly tries to create a company -> 403 Forbidden
    let create_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/companies/from-vergi-levhasi")
                .header(header::AUTHORIZATION, format!("Bearer {readonly_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "text": SAMPLE_VERGI_LEVHASI }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_resp.status(), StatusCode::FORBIDDEN);

    // Owner creates a company, then ClientReadOnly tries to import Luca CSV -> 403 Forbidden
    let owner_create = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/companies/from-vergi-levhasi")
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "text": SAMPLE_VERGI_LEVHASI }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(owner_create.status(), StatusCode::CREATED);
    let company_id = body_to_json(owner_create).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    let readonly_import = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/accounts/import-luca"))
                .header(header::AUTHORIZATION, format!("Bearer {readonly_token}"))
                .body(Body::from("KOD;AD;\n100.01;KASA;\n"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(readonly_import.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn billing_status_and_company_quota_enforcement() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());
    let (token, tenant_id, _) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;

    // 1. Billing status reflects Ofis30 limits (max_companies = 30) and 0 active_companies
    let status_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/billing/status")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(status_resp.status(), StatusCode::OK);
    let status = body_to_json(status_resp).await;
    assert_eq!(status["plan_limits"]["tier"], "Ofis30");
    assert_eq!(status["plan_limits"]["max_companies"], 30);
    assert_eq!(status["usage"]["active_companies"], 0);

    // 2. Simulate tenant at max_companies = 30, then attempt to add one more -> 402 Payment Required
    {
        let mut store = state.store.write().unwrap();
        store.tenants.get_mut(&tenant_id).unwrap().usage.active_companies = 30;
    }

    let exceeded_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/companies/from-vergi-levhasi")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "text": SAMPLE_VERGI_LEVHASI }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(exceeded_resp.status(), StatusCode::PAYMENT_REQUIRED);
}

#[test]
fn local_fs_storage_persists_and_verifies_sha256() {
    let tmp_dir = std::env::temp_dir().join(format!("muhasip-storage-test-{}", Uuid::new_v4()));
    let storage = LocalFsStorage::new(&tmp_dir).expect("create local fs storage");

    let payload = b"KOD;AD;\n100.01;KASA TL;\n";
    let stored = storage
        .put_object("tenants/demo/luca.csv", payload)
        .expect("put_object");
    assert_eq!(stored.size_bytes, payload.len());
    assert_eq!(stored.sha256.len(), 64);

    let fetched = storage
        .get_object("tenants/demo/luca.csv")
        .expect("get_object");
    assert_eq!(fetched, payload);

    // Path traversal must be rejected
    assert!(storage.put_object("../escape.txt", b"bad").is_err());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
