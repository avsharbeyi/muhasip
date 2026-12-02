use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use chrono::{Duration, Utc};
use muhasip_api::auth::Role;
use muhasip_api::build_router;
use muhasip_api::state::{AppState, DocumentStatus};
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

const SAMPLE_LUCA_CSV: &str = "\
KOD;AD;
100.01;KASA TL;
191.20;INDIRILECEK KDV %20;
320.01;SATICILAR;
770;GENEL YONETIM GIDERLERI;
770.99;KKEG GIDERLERI;
950.01;KKEG NAZIM BORC;
951.01;KKEG NAZIM ALACAK;
";

const SAMPLE_FUEL_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>SHL2026000000099</cbc:ID>
  <cbc:UUID>99999999-1111-2222-3333-444444444444</cbc:UUID>
  <cbc:IssueDate>2026-03-15</cbc:IssueDate>
  <cbc:InvoiceTypeCode>SATIS</cbc:InvoiceTypeCode>
  <cbc:DocumentCurrencyCode>TRY</cbc:DocumentCurrencyCode>
  <cac:AccountingSupplierParty>
    <cac:Party>
      <cac:PartyIdentification>
        <cbc:ID schemeID="VKN">6490039946</cbc:ID>
      </cac:PartyIdentification>
      <cac:PartyName>
        <cbc:Name>SHELL TURCAS PETROL A.S.</cbc:Name>
      </cac:PartyName>
    </cac:Party>
  </cac:AccountingSupplierParty>
  <cac:AccountingCustomerParty>
    <cac:Party>
      <cac:PartyIdentification>
        <cbc:ID schemeID="VKN">4810058590</cbc:ID>
      </cac:PartyIdentification>
      <cac:PartyName>
        <cbc:Name>MUHASİP BİLİŞİM LTD. ŞTİ.</cbc:Name>
      </cac:PartyName>
    </cac:Party>
  </cac:AccountingCustomerParty>
  <cac:LegalMonetaryTotal>
    <cbc:PayableAmount currencyID="TRY">1200.00</cbc:PayableAmount>
  </cac:LegalMonetaryTotal>
  <cac:InvoiceLine>
    <cbc:ID>1</cbc:ID>
    <cbc:InvoicedQuantity unitCode="LTR">25</cbc:InvoicedQuantity>
    <cbc:LineExtensionAmount currencyID="TRY">1000.00</cbc:LineExtensionAmount>
    <cac:TaxTotal>
      <cbc:TaxAmount currencyID="TRY">200.00</cbc:TaxAmount>
      <cac:TaxSubtotal>
        <cbc:TaxAmount currencyID="TRY">200.00</cbc:TaxAmount>
        <cbc:Percent>20</cbc:Percent>
        <cac:TaxCategory>
          <cac:TaxScheme>
            <cbc:Name>KDV</cbc:Name>
            <cbc:TaxTypeCode>0015</cbc:TaxTypeCode>
          </cac:TaxScheme>
        </cac:TaxCategory>
      </cac:TaxSubtotal>
    </cac:TaxTotal>
    <cac:Item>
      <cbc:Name>Motorin Akaryakıt</cbc:Name>
    </cac:Item>
    <cac:Price>
      <cbc:PriceAmount currencyID="TRY">40.00</cbc:PriceAmount>
    </cac:Price>
  </cac:InvoiceLine>
</Invoice>"#;

async fn body_to_bytes(resp: axum::response::Response) -> Vec<u8> {
    axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("read response body")
        .to_vec()
}

async fn body_to_json(resp: axum::response::Response) -> Value {
    let bytes = body_to_bytes(resp).await;
    serde_json::from_slice(&bytes).expect("parse response JSON")
}

async fn login_demo(app: &axum::Router) -> (String, Uuid) {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "email": "smmm@ofis.com.tr", "password": "muhasip2026" }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_to_json(resp).await;
    (
        body["token"].as_str().unwrap().to_string(),
        Uuid::parse_str(body["tenant_id"].as_str().unwrap()).unwrap(),
    )
}

async fn create_demo_company(app: &axum::Router, jwt: &str) -> Uuid {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/companies/from-vergi-levhasi")
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "text": SAMPLE_VERGI_LEVHASI }).to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = body_to_json(resp).await;
    Uuid::parse_str(body["id"].as_str().unwrap()).unwrap()
}

#[tokio::test]
async fn rejects_missing_or_invalid_worker_token() {
    let state = AppState::with_demo_seed();
    let app = build_router(state);

    // 1. Missing X-Worker-Token header -> 401
    let req = Request::builder()
        .method(Method::POST)
        .uri("/internal/jobs/lease")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "worker_id": "gpu-1", "lease_seconds": 300 }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // 2. Invalid X-Worker-Token header -> 401
    let req = Request::builder()
        .method(Method::POST)
        .uri("/internal/jobs/lease")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", "wrong-secret-token")
        .body(Body::from(
            json!({ "worker_id": "gpu-1", "lease_seconds": 300 }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // 3. Invalid token on complete endpoint -> 401
    let fake_job = Uuid::new_v4();
    let req = Request::builder()
        .method(Method::POST)
        .uri(format!("/internal/jobs/{fake_job}/complete"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", "wrong-secret-token")
        .body(Body::from(
            json!({ "lease_token": "abc", "confidence": "0.95", "result": {} }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn lease_download_and_complete_ocr_job_happy_path() {
    let state = AppState::with_demo_seed();
    let worker_token = state.worker_token.clone();
    let app = build_router(state.clone());

    let (jwt, tenant_id) = login_demo(&app).await;
    let company_id = create_demo_company(&app, &jwt).await;

    // Upload a PDF -> queues an ocr_extract job
    let pdf_bytes = b"%PDF-1.4\n%muhasip scanned receipt bytes\n".to_vec();
    let upload_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .header("x-filename", "akaryakit_fis.pdf")
        .body(Body::from(pdf_bytes.clone()))
        .unwrap();
    let upload_resp = app.clone().oneshot(upload_req).await.unwrap();
    assert_eq!(upload_resp.status(), StatusCode::CREATED);
    let upload_json = body_to_json(upload_resp).await;
    assert_eq!(upload_json["jobs_queued"], 1);

    // Worker leases job -> 200 OK
    let lease_req = Request::builder()
        .method(Method::POST)
        .uri("/internal/jobs/lease")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({ "worker_id": "gpu-1", "lease_seconds": 300 }).to_string(),
        ))
        .unwrap();
    let lease_resp = app.clone().oneshot(lease_req).await.unwrap();
    assert_eq!(lease_resp.status(), StatusCode::OK);
    let leased = body_to_json(lease_resp).await;
    let job_id = leased["job_id"].as_str().unwrap().to_string();
    let lease_token = leased["lease_token"].as_str().unwrap().to_string();
    let download_path = leased["download_path"].as_str().unwrap().to_string();
    assert_eq!(leased["job_type"], "ocr_extract");
    assert_eq!(leased["company_nace"], "62.01.01");
    assert!(download_path.starts_with(&format!("/internal/jobs/{job_id}/blob?lease_token=")));

    // Second lease request when queue is empty -> 204 No Content
    let empty_lease_req = Request::builder()
        .method(Method::POST)
        .uri("/internal/jobs/lease")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({ "worker_id": "gpu-2", "lease_seconds": 300 }).to_string(),
        ))
        .unwrap();
    let empty_resp = app.clone().oneshot(empty_lease_req).await.unwrap();
    assert_eq!(empty_resp.status(), StatusCode::NO_CONTENT);

    // Worker downloads blob with lease_token -> 200 OK and exact bytes
    let blob_req = Request::builder()
        .method(Method::GET)
        .uri(&download_path)
        .header("x-worker-token", &worker_token)
        .body(Body::empty())
        .unwrap();
    let blob_resp = app.clone().oneshot(blob_req).await.unwrap();
    assert_eq!(blob_resp.status(), StatusCode::OK);
    let downloaded = body_to_bytes(blob_resp).await;
    assert_eq!(downloaded, pdf_bytes);

    // Worker completes job -> 200 OK
    let complete_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/internal/jobs/{job_id}/complete"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({
                "lease_token": lease_token,
                "confidence": "0.94",
                "result": {
                    "vendor_vkn": "6490039946",
                    "total_amount": "1200.00",
                    "tier_used": "tier3a_paddle_vllm"
                }
            })
            .to_string(),
        ))
        .unwrap();
    let complete_resp = app.clone().oneshot(complete_req).await.unwrap();
    assert_eq!(complete_resp.status(), StatusCode::OK);

    // Verify document status moved to needs_review
    let store = state.store.read().unwrap();
    let docs = store.documents.get(&(tenant_id, company_id)).unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].status, DocumentStatus::NeedsReview);
}

#[tokio::test]
async fn rejects_stale_lease_token_from_zombie_worker() {
    let state = AppState::with_demo_seed();
    let worker_token = state.worker_token.clone();
    let app = build_router(state.clone());

    let (jwt, tenant_id) = login_demo(&app).await;
    let company_id = create_demo_company(&app, &jwt).await;

    // Upload a PDF -> queues job
    let upload_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .header("x-filename", "stale_test.pdf")
        .body(Body::from(b"%PDF-1.4\nstale lease test".to_vec()))
        .unwrap();
    let upload_resp = app.clone().oneshot(upload_req).await.unwrap();
    assert_eq!(upload_resp.status(), StatusCode::CREATED);

    // Worker A leases the job
    let lease_a_req = Request::builder()
        .method(Method::POST)
        .uri("/internal/jobs/lease")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({ "worker_id": "zombie-gpu-1", "lease_seconds": 60 }).to_string(),
        ))
        .unwrap();
    let lease_a_resp = app.clone().oneshot(lease_a_req).await.unwrap();
    assert_eq!(lease_a_resp.status(), StatusCode::OK);
    let lease_a = body_to_json(lease_a_resp).await;
    let job_id = lease_a["job_id"].as_str().unwrap().to_string();
    let lease_token_a = lease_a["lease_token"].as_str().unwrap().to_string();

    // Force lease expiration to simulate Worker A hanging past lease_expires_at
    {
        let mut store = state.store.write().unwrap();
        let jobs = store
            .extraction_jobs
            .get_mut(&(tenant_id, company_id))
            .unwrap();
        jobs[0].lease_expires_at = Some(Utc::now() - Duration::seconds(10));
    }

    // Worker B reclaims the expired job -> gets a fresh lease_token and attempt_count == 2
    let lease_b_req = Request::builder()
        .method(Method::POST)
        .uri("/internal/jobs/lease")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({ "worker_id": "healthy-gpu-2", "lease_seconds": 300 }).to_string(),
        ))
        .unwrap();
    let lease_b_resp = app.clone().oneshot(lease_b_req).await.unwrap();
    assert_eq!(lease_b_resp.status(), StatusCode::OK);
    let lease_b = body_to_json(lease_b_resp).await;
    let lease_token_b = lease_b["lease_token"].as_str().unwrap().to_string();
    assert_eq!(lease_b["job_id"].as_str().unwrap(), job_id);
    assert_ne!(lease_token_a, lease_token_b);

    {
        let store = state.store.read().unwrap();
        let jobs = store.extraction_jobs.get(&(tenant_id, company_id)).unwrap();
        assert_eq!(jobs[0].attempt_count, 2);
    }

    // Zombie Worker A tries to download blob with stale lease_token -> 409 Conflict
    let stale_blob_req = Request::builder()
        .method(Method::GET)
        .uri(format!(
            "/internal/jobs/{job_id}/blob?lease_token={lease_token_a}"
        ))
        .header("x-worker-token", &worker_token)
        .body(Body::empty())
        .unwrap();
    let stale_blob_resp = app.clone().oneshot(stale_blob_req).await.unwrap();
    assert_eq!(stale_blob_resp.status(), StatusCode::CONFLICT);

    // Zombie Worker A tries to complete with stale lease_token -> 409 Conflict
    let stale_complete_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/internal/jobs/{job_id}/complete"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({
                "lease_token": lease_token_a,
                "confidence": "0.91",
                "result": { "zombie": true }
            })
            .to_string(),
        ))
        .unwrap();
    let stale_complete_resp = app.clone().oneshot(stale_complete_req).await.unwrap();
    assert_eq!(stale_complete_resp.status(), StatusCode::CONFLICT);

    // Healthy Worker B completes with active lease_token -> 200 OK
    let valid_complete_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/internal/jobs/{job_id}/complete"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({
                "lease_token": lease_token_b,
                "confidence": "0.96",
                "result": { "zombie": false }
            })
            .to_string(),
        ))
        .unwrap();
    let valid_complete_resp = app.clone().oneshot(valid_complete_req).await.unwrap();
    assert_eq!(valid_complete_resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn approve_exported_voucher_returns_409_and_client_readonly_forbidden_from_audit_logs() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());

    let (jwt, tenant_id) = login_demo(&app).await;
    let company_id = create_demo_company(&app, &jwt).await;

    // Import Luca chart of accounts so Pre-Flight passes before export
    let import_req = Request::builder()
        .method(Method::POST)
        .uri(format!(
            "/api/v1/companies/{company_id}/accounts/import-luca"
        ))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .body(Body::from(SAMPLE_LUCA_CSV))
        .unwrap();
    let import_resp = app.clone().oneshot(import_req).await.unwrap();
    assert_eq!(import_resp.status(), StatusCode::OK);

    // Upload deterministic XML invoice -> creates a Draft voucher
    let upload_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .header("x-filename", "fuel.xml")
        .body(Body::from(SAMPLE_FUEL_XML))
        .unwrap();
    let upload_resp = app.clone().oneshot(upload_req).await.unwrap();
    assert_eq!(upload_resp.status(), StatusCode::CREATED);

    // List vouchers to get voucher_id
    let list_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/companies/{company_id}/vouchers"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .body(Body::empty())
        .unwrap();
    let list_resp = app.clone().oneshot(list_req).await.unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let vouchers = body_to_json(list_resp).await;
    let voucher_id = vouchers[0]["id"].as_str().unwrap();

    // Approve voucher -> 200 OK
    let approve_req = Request::builder()
        .method(Method::POST)
        .uri(format!(
            "/api/v1/companies/{company_id}/vouchers/{voucher_id}/approve"
        ))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .body(Body::empty())
        .unwrap();
    let approve_resp = app.clone().oneshot(approve_req).await.unwrap();
    assert_eq!(approve_resp.status(), StatusCode::OK);

    // Export to Luca -> marks voucher Exported
    let export_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/companies/{company_id}/exports/luca"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .body(Body::empty())
        .unwrap();
    let export_resp = app.clone().oneshot(export_req).await.unwrap();
    assert_eq!(export_resp.status(), StatusCode::OK);

    // Approving an already Exported voucher without reopening -> 409 Conflict
    let reapprove_req = Request::builder()
        .method(Method::POST)
        .uri(format!(
            "/api/v1/companies/{company_id}/vouchers/{voucher_id}/approve"
        ))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .body(Body::empty())
        .unwrap();
    let reapprove_resp = app.clone().oneshot(reapprove_req).await.unwrap();
    assert_eq!(reapprove_resp.status(), StatusCode::CONFLICT);

    // Register a ClientReadOnly user and verify GET /api/v1/audit-logs -> 403 Forbidden
    state.register_user(
        tenant_id,
        "client@mukellef.com.tr",
        "clientpass",
        Role::ClientReadOnly,
    );
    let client_login_req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "email": "client@mukellef.com.tr", "password": "clientpass" }).to_string(),
        ))
        .unwrap();
    let client_login_resp = app.clone().oneshot(client_login_req).await.unwrap();
    assert_eq!(client_login_resp.status(), StatusCode::OK);
    let client_jwt = body_to_json(client_login_resp).await["token"]
        .as_str()
        .unwrap()
        .to_string();

    let audit_req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/audit-logs")
        .header(header::AUTHORIZATION, format!("Bearer {client_jwt}"))
        .body(Body::empty())
        .unwrap();
    let audit_resp = app.clone().oneshot(audit_req).await.unwrap();
    assert_eq!(audit_resp.status(), StatusCode::FORBIDDEN);
}
