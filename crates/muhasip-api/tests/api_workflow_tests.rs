use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use muhasip_api::auth::Role;
use muhasip_api::build_router;
use muhasip_api::state::AppState;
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

fn sample_fuel_ubl_xml(ettn: &str, buyer_vkn: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>SHL2026000000001</cbc:ID>
  <cbc:UUID>{ettn}</cbc:UUID>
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
        <cbc:ID schemeID="VKN">{buyer_vkn}</cbc:ID>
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
</Invoice>"#
    )
}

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

async fn create_company(app: &axum::Router, token: &str) -> String {
    let resp = app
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
    assert_eq!(resp.status(), StatusCode::CREATED);
    body_to_json(resp).await["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn full_api_workflow_upload_approve_export_reopen_delta_and_audit() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());

    // 1. Login as seeded OfficeOwner and register Intern + Accountant in same tenant
    let (owner_token, tenant_id, _) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    state.register_user(tenant_id, "stajyer@ofis.com.tr", "intern123", Role::Intern);
    state.register_user(
        tenant_id,
        "muhasebeci@ofis.com.tr",
        "acc123",
        Role::Accountant,
    );

    let (intern_token, _, _) = login_as(&app, "stajyer@ofis.com.tr", "intern123").await;
    let (accountant_token, _, _) = login_as(&app, "muhasebeci@ofis.com.tr", "acc123").await;

    // 2. Create company from Vergi Levhasi
    let company_id = create_company(&app, &owner_token).await;

    // 3. Import CP1254 Luca account plan CSV
    let import_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/accounts/import-luca"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header(header::CONTENT_TYPE, "text/csv")
                .body(Body::from(SAMPLE_LUCA_CSV))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(import_resp.status(), StatusCode::OK);

    // 4. Intern uploads UBL-TR fuel XML -> 201 Created
    let xml = sample_fuel_ubl_xml("11111111-2222-3333-4444-555555555555", "4810058590");
    let upload_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {intern_token}"))
                .header("X-Filename", "shell_fuel.xml")
                .body(Body::from(xml))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(upload_resp.status(), StatusCode::CREATED);
    let upload_json = body_to_json(upload_resp).await;
    assert_eq!(upload_json["documents_created"], 1);
    assert_eq!(upload_json["vouchers_created"], 1);
    assert_eq!(upload_json["jobs_queued"], 0);

    // 5. Verify Draft voucher created with 70/30 + 950/951 memo lines
    let list_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/companies/{company_id}/vouchers"))
                .header(header::AUTHORIZATION, format!("Bearer {accountant_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let vouchers = body_to_json(list_resp).await;
    let vouchers_arr = vouchers.as_array().unwrap();
    assert_eq!(vouchers_arr.len(), 1);
    let voucher = &vouchers_arr[0];
    let voucher_id = voucher["id"].as_str().unwrap().to_string();
    assert_eq!(voucher["approval_status"], "Draft");
    assert_eq!(voucher["entry_version"], 1);

    let lines = voucher["lines"].as_array().unwrap();
    assert!(lines.iter().any(|l| l["account_code"] == "770" && l["debit_try"] == "700.00"));
    assert!(lines.iter().any(|l| l["account_code"] == "770.99"));
    assert!(lines.iter().any(|l| l["account_code"] == "950.01" && l["is_memo_account"] == true));
    assert!(lines.iter().any(|l| l["account_code"] == "951.01" && l["is_memo_account"] == true));

    // 6. Intern fails to approve (403 Forbidden)
    let intern_approve = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/vouchers/{voucher_id}/approve"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {intern_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(intern_approve.status(), StatusCode::FORBIDDEN);

    // 7. Accountant approves (200 OK)
    let approve_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/vouchers/{voucher_id}/approve"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {accountant_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(approve_resp.status(), StatusCode::OK);
    assert_eq!(body_to_json(approve_resp).await["approval_status"], "Approved");

    // 8. Export Luca .xlsx -> 200 OK, ZIP/XLSX magic "PK"
    let export1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/luca?format=xlsx"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {accountant_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(export1.status(), StatusCode::OK);
    let disp = export1
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(disp.contains("luca_export.xlsx"));
    let xlsx_bytes = body_to_bytes(export1).await;
    assert!(xlsx_bytes.len() > 100);
    assert_eq!(&xlsx_bytes[..2], b"PK");

    // 9. Immediate second export -> 409 Conflict (delta-only!)
    let export2 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/luca?format=xlsx"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {accountant_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(export2.status(), StatusCode::CONFLICT);

    // 10. Reopen voucher -> Draft, entry_version == 2
    let reopen_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/vouchers/{voucher_id}/reopen"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {accountant_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reopen_resp.status(), StatusCode::OK);
    let reopened = body_to_json(reopen_resp).await;
    assert_eq!(reopened["approval_status"], "Draft");
    assert_eq!(reopened["entry_version"], 2);

    // 11. Re-approve voucher -> Approved, entry_version == 2
    let reapprove_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/vouchers/{voucher_id}/approve"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {accountant_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reapprove_resp.status(), StatusCode::OK);
    assert_eq!(body_to_json(reapprove_resp).await["entry_version"], 2);

    // 12. Delta re-export succeeds (200 OK, XLSX magic "PK")
    let export3 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/luca?format=xlsx"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {accountant_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(export3.status(), StatusCode::OK);
    let xlsx_bytes_v2 = body_to_bytes(export3).await;
    assert_eq!(&xlsx_bytes_v2[..2], b"PK");

    // 13. Verify audit_logs recorded approve + reopen + export
    let audit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/v1/audit-logs")
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(audit_resp.status(), StatusCode::OK);
    let logs = body_to_json(audit_resp).await;
    let actions: Vec<&str> = logs
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["action"].as_str().unwrap())
        .collect();
    assert!(actions.contains(&"voucher.approved"));
    assert!(actions.contains(&"voucher.reopened"));
    assert!(actions.contains(&"export.luca"));
}

#[tokio::test]
async fn dedup_wrong_vkn_memory_guard_ocr_quota_and_preflight_validation() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());
    let (owner_token, tenant_id, _) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    let company_id = create_company(&app, &owner_token).await;

    // 1. Upload XML -> 201 Created
    let xml = sample_fuel_ubl_xml("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee", "4810058590");
    let r1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "inv1.xml")
                .body(Body::from(xml.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r1.status(), StatusCode::CREATED);

    // 2. Exact duplicate file (same SHA-256) -> 409 Conflict
    let r_dup_sha = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "inv1_copy.xml")
                .body(Body::from(xml.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r_dup_sha.status(), StatusCode::CONFLICT);

    // 3. Different SHA-256 (extra newline) but same ETTN -> 409 Conflict
    let r_dup_ettn = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "inv1_ettn_dup.xml")
                .body(Body::from(format!("{xml}\n")))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r_dup_ettn.status(), StatusCode::CONFLICT);

    // 4. WrongCompanyVkn XML -> 201 Created with warning and 0 vouchers created
    let wrong_vkn_xml = sample_fuel_ubl_xml("99999999-2222-3333-4444-555555555555", "1111111111");
    let r_wrong = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "wrong_vkn.xml")
                .body(Body::from(wrong_vkn_xml))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r_wrong.status(), StatusCode::CREATED);
    let wrong_json = body_to_json(r_wrong).await;
    assert_eq!(wrong_json["vouchers_created"], 0);
    assert!(!wrong_json["warnings"].as_array().unwrap().is_empty());

    // 5. Approve voucher WITHOUT importing Luca accounts -> export fails PreFlight with 422
    let vouchers = body_to_json(
        app.clone()
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri(format!("/api/v1/companies/{company_id}/vouchers"))
                    .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;
    let voucher_id = vouchers[0]["id"].as_str().unwrap();

    let app_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/vouchers/{voucher_id}/approve"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(app_resp.status(), StatusCode::OK);

    let preflight_fail = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/luca?format=csv"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(preflight_fail.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let pf_json = body_to_json(preflight_fail).await;
    assert!(!pf_json["issues"].as_array().unwrap().is_empty());

    // 6. Mega-vendor memory guard: Shell VknOnly -> 400 Bad Request, VknAndItem -> 201 Created
    let bad_mem = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/memory"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "direction": "Purchase",
                        "counterparty_vkn": "6490039946",
                        "match_scope": "VknOnly",
                        "item_pattern": null,
                        "target_account": "770",
                        "expense_policy": "FullDeductible"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_mem.status(), StatusCode::BAD_REQUEST);

    let ok_mem = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/memory"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "direction": "Purchase",
                        "counterparty_vkn": "6490039946",
                        "match_scope": "VknAndItem",
                        "item_pattern": "motorin",
                        "target_account": "770",
                        "expense_policy": "PassengerCar7030"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok_mem.status(), StatusCode::CREATED);

    // 7. Non-XML PDF upload queues OCR job; exceeding OCR quota returns 402
    let pdf_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "receipt.pdf")
                .body(Body::from(b"%PDF-1.4 fake receipt bytes".to_vec()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pdf_resp.status(), StatusCode::CREATED);
    assert_eq!(body_to_json(pdf_resp).await["jobs_queued"], 1);

    {
        let mut store = state.store.write().unwrap();
        let tenant = store.tenants.get_mut(&tenant_id).unwrap();
        tenant.usage.monthly_ocr_used = tenant.plan_tier.limits().ocr_grace_limit();
    }

    let quota_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "receipt2.pdf")
                .body(Body::from(b"%PDF-1.4 another receipt".to_vec()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(quota_resp.status(), StatusCode::PAYMENT_REQUIRED);
}

#[tokio::test]
async fn tenant_isolation_and_client_readonly_rbac_on_workflow_routes() {
    let state = AppState::with_demo_seed();
    let tenant_b = state.register_tenant("Ofis B", PlanTier::Ofis30);
    state.register_user(tenant_b, "owner@ofis-b.com.tr", "secretB", Role::OfficeOwner);

    let app = build_router(state.clone());
    let (owner_a, tenant_a, _) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    state.register_user(tenant_a, "ro@ofis.com.tr", "ro123", Role::ClientReadOnly);

    let (ro_a, _, _) = login_as(&app, "ro@ofis.com.tr", "ro123").await;
    let (owner_b, _, _) = login_as(&app, "owner@ofis-b.com.tr", "secretB").await;

    let company_a = create_company(&app, &owner_a).await;

    // ClientReadOnly gets 403 on upload, memory, export
    let ro_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_a}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {ro_a}"))
                .header("X-Filename", "test.xml")
                .body(Body::from("<Invoice/>"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ro_upload.status(), StatusCode::FORBIDDEN);

    let ro_export = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_a}/exports/luca"))
                .header(header::AUTHORIZATION, format!("Bearer {ro_a}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ro_export.status(), StatusCode::FORBIDDEN);

    // Tenant B gets 404 on Tenant A's vouchers, upload, export
    let b_vouchers = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/companies/{company_a}/vouchers"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_b}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_vouchers.status(), StatusCode::NOT_FOUND);

    let b_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_a}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_b}"))
                .header("X-Filename", "test.xml")
                .body(Body::from("<Invoice/>"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_upload.status(), StatusCode::NOT_FOUND);

    let b_export = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_a}/exports/luca"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_b}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_export.status(), StatusCode::NOT_FOUND);
}
