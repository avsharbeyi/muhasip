use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use muhasip_api::build_router;
use muhasip_api::ollama_ocr::{
    extracted_to_normalized_document, parse_ollama_json_payload, ExtractedLineJson,
    ExtractedReceiptJson,
};
use muhasip_api::state::{AppState, DocumentStatus};
use muhasip_domain::{DocumentDirection, DocumentType, PaymentMethod};
use muhasip_ledger::{verify_voucher_balance, ApprovalStatus, JournalEntry};
use rust_decimal::Decimal;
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
async fn parses_fenced_turkish_receipt_json_and_generates_balanced_voucher_on_complete() {
    // 1. Parse fenced markdown JSON from Ollama (realistic Shell fuel receipt)
    let raw_fenced_ollama_output = r#"```json
{
  "doc_no": "OKC-2026-00412",
  "document_date": "2026-03-18",
  "counterparty_vkn": "6490039946",
  "counterparty_name": "SHELL TURCAS PETROL A.S.",
  "currency": "TRY",
  "payment_method": "cash",
  "total_payable": "1200.00",
  "lines": [
    {
      "description": "Motorin Akaryakıt",
      "net_amount": "1000.00",
      "vat_rate": "0.20",
      "vat_amount": "200.00",
      "is_passenger_car_related": true
    }
  ]
}
```"#;

    let extracted = parse_ollama_json_payload(raw_fenced_ollama_output)
        .expect("should strip markdown fences and parse Turkish Shell receipt JSON");
    assert_eq!(extracted.doc_no.as_deref(), Some("OKC-2026-00412"));
    assert_eq!(extracted.counterparty_vkn.as_deref(), Some("6490039946"));
    assert_eq!(extracted.lines.len(), 1);
    assert_eq!(extracted.lines[0].net_amount, Decimal::new(100000, 2));
    assert_eq!(extracted.lines[0].vat_amount, Decimal::new(20000, 2));

    let doc_preview = extracted_to_normalized_document(Uuid::new_v4(), &extracted);
    assert_eq!(doc_preview.doc_type, DocumentType::OkcReceipt);
    assert_eq!(doc_preview.direction, DocumentDirection::Purchase);
    assert_eq!(doc_preview.payment_method, PaymentMethod::Cash);
    assert_eq!(doc_preview.currency, "TRY");
    assert_eq!(doc_preview.total_payable, Decimal::new(120000, 2));

    // 2. End-to-end API flow: upload dummy .jpg -> lease ocr_extract -> complete -> GET /vouchers
    let state = AppState::with_demo_seed();
    let worker_token = state.worker_token.clone();
    let app = build_router(state.clone());

    let (jwt, tenant_id) = login_demo(&app).await;
    let company_id = create_demo_company(&app, &jwt).await;

    let dummy_jpg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F'];
    let upload_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .header("x-filename", "shell_akaryakit_fis.jpg")
        .body(Body::from(dummy_jpg))
        .unwrap();
    let upload_resp = app.clone().oneshot(upload_req).await.unwrap();
    assert_eq!(upload_resp.status(), StatusCode::CREATED);
    let upload_json = body_to_json(upload_resp).await;
    assert_eq!(upload_json["jobs_queued"], 1);
    assert_eq!(upload_json["vouchers_created"], 0);

    // Lease the ocr_extract job
    let lease_req = Request::builder()
        .method(Method::POST)
        .uri("/internal/jobs/lease")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({ "worker_id": "ollama-local", "lease_seconds": 300 }).to_string(),
        ))
        .unwrap();
    let lease_resp = app.clone().oneshot(lease_req).await.unwrap();
    assert_eq!(lease_resp.status(), StatusCode::OK);
    let leased = body_to_json(lease_resp).await;
    assert_eq!(leased["job_type"], "ocr_extract");
    let job_id = leased["job_id"].as_str().unwrap().to_string();
    let lease_token = leased["lease_token"].as_str().unwrap().to_string();

    // Complete job with structured Shell fuel receipt JSON
    let complete_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/internal/jobs/{job_id}/complete"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({
                "lease_token": lease_token,
                "confidence": "0.92",
                "result": serde_json::to_value(&extracted).unwrap(),
            })
            .to_string(),
        ))
        .unwrap();
    let complete_resp = app.clone().oneshot(complete_req).await.unwrap();
    assert_eq!(complete_resp.status(), StatusCode::OK);

    // Verify document moved to needs_review and has normalized document attached
    {
        let store = state.store.read().unwrap();
        let docs = store.documents.get(&(tenant_id, company_id)).unwrap();
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].status, DocumentStatus::NeedsReview);
        assert!(docs[0].normalized.is_some());
    }

    // Fetch GET /api/v1/companies/{company_id}/vouchers and assert balanced Draft voucher with 70/30 KKEG + 950.01/951.01
    let vouchers_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/companies/{company_id}/vouchers"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .body(Body::empty())
        .unwrap();
    let vouchers_resp = app.clone().oneshot(vouchers_req).await.unwrap();
    assert_eq!(vouchers_resp.status(), StatusCode::OK);
    let vouchers_json = body_to_json(vouchers_resp).await;
    let vouchers: Vec<JournalEntry> =
        serde_json::from_value(vouchers_json).expect("deserialize vouchers");

    assert_eq!(vouchers.len(), 1, "expected 1 auto-generated Draft voucher");
    let voucher = &vouchers[0];
    assert_eq!(voucher.approval_status, ApprovalStatus::Draft);
    verify_voucher_balance(voucher).expect("auto-generated voucher must be strictly balanced");

    // Check 70/30 KKEG accounts and 950.01 / 951.01 memo accounts
    let has_770 = voucher
        .lines
        .iter()
        .any(|l| l.account_code == "770" && l.debit_try == Decimal::new(70000, 2));
    let has_kkeg_770_99 = voucher
        .lines
        .iter()
        .any(|l| l.account_code == "770.99" && l.debit_try > Decimal::ZERO);
    let has_memo_950 = voucher
        .lines
        .iter()
        .any(|l| l.account_code == "950.01" && l.is_memo_account && l.debit_try == Decimal::new(36000, 2));
    let has_memo_951 = voucher
        .lines
        .iter()
        .any(|l| l.account_code == "951.01" && l.is_memo_account && l.credit_try == Decimal::new(36000, 2));

    assert!(has_770, "expected 770 deductible debit 700.00 in {:?}", voucher.lines);
    assert!(has_kkeg_770_99, "expected 770.99 KKEG debit in {:?}", voucher.lines);
    assert!(has_memo_950, "expected 950.01 memo debit 360.00 in {:?}", voucher.lines);
    assert!(has_memo_951, "expected 951.01 memo credit 360.00 in {:?}", voucher.lines);
}

#[tokio::test]
async fn unrecognized_ocr_item_falls_back_to_770_draft_voucher_and_defaults_missing_fields() {
    // Missing date, missing currency, missing payment_method, unrecognized item description
    let extracted = ExtractedReceiptJson {
        doc_no: Some("FIS-99".to_string()),
        document_date: None,
        counterparty_vkn: Some("1111111111".to_string()),
        counterparty_name: Some("BILINMEYEN TEDARIKCI LTD".to_string()),
        currency: None,
        payment_method: Some("open_account".to_string()),
        total_payable: None,
        top_kdv: None,
        lines: vec![ExtractedLineJson {
            description: "Bilinmeyen Özel Sarf Malzeme XYZ".to_string(),
            gross_amount: None,
            net_amount: Decimal::new(50000, 2),
            vat_rate: Decimal::new(20, 2),
            vat_amount: Decimal::new(10000, 2),
            is_passenger_car_related: None,
        }],
    };

    let normalized = extracted_to_normalized_document(Uuid::new_v4(), &extracted);
    assert_eq!(normalized.currency, "TRY");
    assert_eq!(normalized.payment_method, PaymentMethod::OpenAccount);
    assert_eq!(normalized.total_payable, Decimal::new(60000, 2));

    let state = AppState::with_demo_seed();
    let worker_token = state.worker_token.clone();
    let app = build_router(state);

    let (jwt, _) = login_demo(&app).await;
    let company_id = create_demo_company(&app, &jwt).await;

    let upload_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .header("x-filename", "unknown_receipt.png")
        .body(Body::from(vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]))
        .unwrap();
    let upload_resp = app.clone().oneshot(upload_req).await.unwrap();
    assert_eq!(upload_resp.status(), StatusCode::CREATED);

    let lease_req = Request::builder()
        .method(Method::POST)
        .uri("/internal/jobs/lease")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({ "worker_id": "ollama-local", "lease_seconds": 300 }).to_string(),
        ))
        .unwrap();
    let lease_resp = app.clone().oneshot(lease_req).await.unwrap();
    assert_eq!(lease_resp.status(), StatusCode::OK);
    let leased = body_to_json(lease_resp).await;
    let job_id = leased["job_id"].as_str().unwrap();
    let lease_token = leased["lease_token"].as_str().unwrap();

    let complete_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/internal/jobs/{job_id}/complete"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-worker-token", &worker_token)
        .body(Body::from(
            json!({
                "lease_token": lease_token,
                "confidence": "0.75",
                "result": serde_json::to_value(&extracted).unwrap(),
            })
            .to_string(),
        ))
        .unwrap();
    let complete_resp = app.clone().oneshot(complete_req).await.unwrap();
    assert_eq!(complete_resp.status(), StatusCode::OK);

    let vouchers_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/companies/{company_id}/vouchers"))
        .header(header::AUTHORIZATION, format!("Bearer {jwt}"))
        .body(Body::empty())
        .unwrap();
    let vouchers_resp = app.clone().oneshot(vouchers_req).await.unwrap();
    assert_eq!(vouchers_resp.status(), StatusCode::OK);
    let vouchers: Vec<JournalEntry> = serde_json::from_value(body_to_json(vouchers_resp).await)
        .expect("deserialize fallback vouchers");

    assert_eq!(vouchers.len(), 1);
    assert_eq!(vouchers[0].approval_status, ApprovalStatus::Draft);
    verify_voucher_balance(&vouchers[0]).expect("fallback voucher must be balanced");
    assert!(
        vouchers[0].lines.iter().any(|l| l.account_code == "770" && l.debit_try == Decimal::new(50000, 2)),
        "expected fallback 770 debit 500.00 in {:?}",
        vouchers[0].lines
    );
}
