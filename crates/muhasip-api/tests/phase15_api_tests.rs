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

fn sample_tevkifat_ubl_xml(ettn: &str, buyer_vkn: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>YAZ2026000000002</cbc:ID>
  <cbc:UUID>{ettn}</cbc:UUID>
  <cbc:IssueDate>2026-03-18</cbc:IssueDate>
  <cbc:InvoiceTypeCode>TEVKIFAT</cbc:InvoiceTypeCode>
  <cbc:DocumentCurrencyCode>TRY</cbc:DocumentCurrencyCode>
  <cac:AccountingSupplierParty>
    <cac:Party>
      <cac:PartyIdentification>
        <cbc:ID schemeID="VKN">4810058581</cbc:ID>
      </cac:PartyIdentification>
      <cac:PartyName>
        <cbc:Name>ANADOLU YAZILIM A.S.</cbc:Name>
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
    <cbc:PayableAmount currencyID="TRY">2200.00</cbc:PayableAmount>
  </cac:LegalMonetaryTotal>
  <cac:InvoiceLine>
    <cbc:ID>1</cbc:ID>
    <cbc:InvoicedQuantity unitCode="C62">1</cbc:InvoicedQuantity>
    <cbc:LineExtensionAmount currencyID="TRY">2000.00</cbc:LineExtensionAmount>
    <cac:TaxTotal>
      <cbc:TaxAmount currencyID="TRY">400.00</cbc:TaxAmount>
      <cac:TaxSubtotal>
        <cbc:TaxableAmount currencyID="TRY">2000.00</cbc:TaxableAmount>
        <cbc:TaxAmount currencyID="TRY">400.00</cbc:TaxAmount>
        <cbc:Percent>20</cbc:Percent>
        <cac:TaxCategory>
          <cac:TaxScheme>
            <cbc:Name>KDV</cbc:Name>
            <cbc:TaxTypeCode>0015</cbc:TaxTypeCode>
          </cac:TaxScheme>
        </cac:TaxCategory>
      </cac:TaxSubtotal>
    </cac:TaxTotal>
    <cac:WithholdingTaxTotal>
      <cbc:TaxAmount currencyID="TRY">200.00</cbc:TaxAmount>
      <cac:TaxSubtotal>
        <cbc:TaxableAmount currencyID="TRY">400.00</cbc:TaxableAmount>
        <cbc:TaxAmount currencyID="TRY">200.00</cbc:TaxAmount>
        <cbc:Percent>50</cbc:Percent>
        <cac:TaxCategory>
          <cac:TaxScheme>
            <cbc:Name>KDV Tevkifati</cbc:Name>
            <cbc:TaxTypeCode>601</cbc:TaxTypeCode>
          </cac:TaxScheme>
        </cac:TaxCategory>
      </cac:TaxSubtotal>
    </cac:WithholdingTaxTotal>
    <cac:Item>
      <cbc:Name>Ozel Yazilim Gelistirme Hizmeti</cbc:Name>
    </cac:Item>
    <cac:Price>
      <cbc:PriceAmount currencyID="TRY">2000.00</cbc:PriceAmount>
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

async fn login_as(app: &axum::Router, email: &str, password: &str) -> (String, Uuid) {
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
    (token, tenant_id)
}

async fn create_company(app: &axum::Router, token: &str, book_type: Option<&str>) -> String {
    let mut payload = json!({ "text": SAMPLE_VERGI_LEVHASI });
    if let Some(bt) = book_type {
        payload["book_type"] = json!(bt);
    }
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/companies/from-vergi-levhasi")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    body_to_json(resp).await["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn bilanco_company_exports_gib_bdp_kdv1_and_kdv2_xml() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());

    let (owner_token, _tenant_id) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    let company_id = create_company(&app, &owner_token, Some("Bilanco")).await;

    // 1. Upload fuel invoice (70/30 -> deductible VAT 140.00)
    let fuel_xml = sample_fuel_ubl_xml("11111111-1111-1111-1111-111111111111", "4810058590");
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "fuel.xml")
                .body(Body::from(fuel_xml))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // 2. Upload tevkifatlı invoice (vendor VAT 200.00 deductible, 7491 pending KDV-2 200.00 excluded)
    let tevkifat_xml =
        sample_tevkifat_ubl_xml("22222222-2222-2222-2222-222222222222", "4810058590");
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "tevkifat.xml")
                .body(Body::from(tevkifat_xml))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // 3. List vouchers and approve both
    let list_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/companies/{company_id}/vouchers"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let vouchers = body_to_json(list_resp).await;
    let voucher_arr = vouchers.as_array().expect("vouchers array");
    assert_eq!(voucher_arr.len(), 2);

    for v in voucher_arr {
        let vid = v["id"].as_str().unwrap();
        let approve_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!(
                        "/api/v1/companies/{company_id}/vouchers/{vid}/approve"
                    ))
                    .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(approve_resp.status(), StatusCode::OK);
    }

    // 4. Export KDV-1 XML for 2026-03
    let kdv1_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/gib-bdp?type=kdv1&year=2026&month=3&prev_carried_vat=0"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(kdv1_resp.status(), StatusCode::OK);
    let ct1 = kdv1_resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        ct1.contains("application/xml"),
        "expected application/xml content type, got: {ct1}"
    );
    let disp1 = kdv1_resp
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        disp1.contains("KDV1_4810058590_2026_03.xml"),
        "expected KDV1 filename in Content-Disposition, got: {disp1}"
    );
    let kdv1_xml = String::from_utf8(body_to_bytes(kdv1_resp).await).expect("UTF-8 XML");
    assert!(kdv1_xml.contains("<beyanname"));
    assert!(kdv1_xml.contains("<buDonemeAitIndirilecekKdv>340.00</buDonemeAitIndirilecekKdv>"));
    assert!(
        kdv1_xml.contains("<odenmedigiIcinHaricTutulanKdv2>200.00</odenmedigiIcinHaricTutulanKdv2>")
    );
    assert!(kdv1_xml.contains("<sonrakiDonemeDevredenKdv>340.00</sonrakiDonemeDevredenKdv>"));

    // 5. Export KDV-2 XML for 2026-03
    let kdv2_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/gib-bdp?type=kdv2&year=2026&month=3"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(kdv2_resp.status(), StatusCode::OK);
    let ct2 = kdv2_resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(ct2.contains("application/xml"));
    let kdv2_xml = String::from_utf8(body_to_bytes(kdv2_resp).await).expect("UTF-8 XML");
    assert!(kdv2_xml.contains("<beyanname"));
    assert!(kdv2_xml.contains("<sorumluSifatiylaKdv>200.00</sorumluSifatiylaKdv>"));
    assert!(kdv2_xml.contains("<islemAdedi>1</islemAdedi>"));

    // 6. Verify audit logs recorded for both exports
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
        .filter_map(|l| l["action"].as_str())
        .collect();
    assert!(actions.contains(&"export.gib_bdp_kdv1"));
    assert!(actions.contains(&"export.gib_bdp_kdv2"));
}

#[tokio::test]
async fn serbest_meslek_defers_unpaid_then_books_on_payment_date_and_exports_isletme_csv() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());

    let (owner_token, _tenant_id) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    let company_id = create_company(&app, &owner_token, Some("SerbestMeslek")).await;

    // 1. Upload XML WITHOUT X-Payment-Date -> deferred (pending_cash_settlement == 1)
    let unpaid_xml = sample_fuel_ubl_xml("33333333-3333-3333-3333-333333333333", "4810058590");
    let resp1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "unpaid_fuel.xml")
                .body(Body::from(unpaid_xml))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp1.status(), StatusCode::CREATED);
    let json1 = body_to_json(resp1).await;
    assert_eq!(json1["pending_cash_settlement"], 1);
    assert_eq!(json1["single_entry_created"], 0);
    assert_eq!(json1["vouchers_created"], 0);

    // 2. Upload XML WITH X-Payment-Date: 2026-04-12 -> booked with record_date == 2026-04-12
    let paid_xml = sample_fuel_ubl_xml("44444444-4444-4444-4444-444444444444", "4810058590");
    let resp2 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/documents/upload"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .header("X-Filename", "paid_fuel.xml")
                .header("X-Payment-Date", "2026-04-12")
                .body(Body::from(paid_xml))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp2.status(), StatusCode::CREATED);
    let json2 = body_to_json(resp2).await;
    assert_eq!(json2["pending_cash_settlement"], 0);
    assert_eq!(json2["single_entry_created"], 1);
    assert_eq!(json2["vouchers_created"], 0);

    // 3. GET /single-entry shows booked record with record_date == 2026-04-12 and summary
    let se_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/companies/{company_id}/single-entry"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(se_resp.status(), StatusCode::OK);
    let se_json = body_to_json(se_resp).await;
    let records = se_json["records"].as_array().expect("records array");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["record_date"], "2026-04-12");
    assert_eq!(se_json["summary"]["total_deductible_expense_try"], "700.00");
    assert_eq!(se_json["summary"]["total_vat_input_try"], "140.00");

    // 4. POST /exports/luca-isletme returns 200 OK CP1254 CSV
    let csv_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/exports/luca-isletme"))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(csv_resp.status(), StatusCode::OK);
    let ct = csv_resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        ct.contains("text/csv") && ct.contains("windows-1254"),
        "expected CP1254 CSV content-type, got: {ct}"
    );
    let csv_bytes = body_to_bytes(csv_resp).await;
    let csv_lossy = String::from_utf8_lossy(&csv_bytes);
    assert!(csv_lossy.starts_with("BelgeTarihi;KayitTarihi;Tur;Kategori;Aciklama;"));
    assert!(csv_lossy.contains("12.04.2026"));

    // 5. Verify KDV-1 BDP export also works for SerbestMeslek via single-entry records
    let kdv1_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/gib-bdp?type=kdv1&year=2026&month=4"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(kdv1_resp.status(), StatusCode::OK);
    let kdv1_xml = String::from_utf8(body_to_bytes(kdv1_resp).await).expect("UTF-8 XML");
    assert!(kdv1_xml.contains("<buDonemeAitIndirilecekKdv>140.00</buDonemeAitIndirilecekKdv>"));
}

#[tokio::test]
async fn rbac_blocks_intern_from_gib_bdp_export() {
    let state = AppState::with_demo_seed();
    let app = build_router(state.clone());

    let (owner_token, tenant_id) = login_as(&app, "smmm@ofis.com.tr", "muhasip2026").await;
    state.register_user(tenant_id, "stajyer@ofis.com.tr", "intern123", Role::Intern);
    state.register_user(
        tenant_id,
        "musteri@ofis.com.tr",
        "client123",
        Role::ClientReadOnly,
    );

    let (intern_token, _) = login_as(&app, "stajyer@ofis.com.tr", "intern123").await;
    let (client_token, _) = login_as(&app, "musteri@ofis.com.tr", "client123").await;
    let company_id = create_company(&app, &owner_token, Some("Bilanco")).await;

    // Intern -> 403 Forbidden on gib-bdp
    let intern_bdp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/gib-bdp?type=kdv1&year=2026&month=3"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {intern_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(intern_bdp.status(), StatusCode::FORBIDDEN);

    // ClientReadOnly -> 403 Forbidden on gib-bdp and luca-isletme
    let client_bdp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/gib-bdp?type=kdv1&year=2026&month=3"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {client_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(client_bdp.status(), StatusCode::FORBIDDEN);

    let client_isletme = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/companies/{company_id}/exports/luca-isletme"))
                .header(header::AUTHORIZATION, format!("Bearer {client_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(client_isletme.status(), StatusCode::FORBIDDEN);

    // Cross-tenant isolation -> 404 Not Found on single-entry and gib-bdp
    let other_tenant = state.register_tenant("Other Office", PlanTier::Ofis30);
    state.register_user(
        other_tenant,
        "other@ofis.com.tr",
        "other123",
        Role::OfficeOwner,
    );
    let (other_token, _) = login_as(&app, "other@ofis.com.tr", "other123").await;

    let cross_se = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/v1/companies/{company_id}/single-entry"))
                .header(header::AUTHORIZATION, format!("Bearer {other_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cross_se.status(), StatusCode::NOT_FOUND);

    let cross_bdp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/companies/{company_id}/exports/gib-bdp?type=kdv1&year=2026&month=3"
                ))
                .header(header::AUTHORIZATION, format!("Bearer {other_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cross_bdp.status(), StatusCode::NOT_FOUND);
}
