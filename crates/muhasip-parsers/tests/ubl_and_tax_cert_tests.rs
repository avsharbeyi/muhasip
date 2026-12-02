use std::str::FromStr;

use chrono::NaiveDate;
use muhasip_domain::{
    BookType, CompanyProfile, DocumentDirection, DocumentType, EntityType, FleetType,
    InvoiceLifecycleStatus, KkegExpensePolicy, NormalizedDocument, PaymentMethod, Tckn, Vkn,
};
use muhasip_parsers::{
    parse_ubl_tr_invoice, parse_vergi_levhasi_text, validate_document_ownership, ParserError,
    TaxCertificateData,
};
use rust_decimal::Decimal;
use uuid::Uuid;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

fn sample_ltd_company() -> CompanyProfile {
    CompanyProfile {
        vkn: Some(Vkn::parse("4810058590").unwrap()),
        tckn: None,
        sgk_workplace_nos: vec![],
        primary_nace: "62.01.01".to_string(),
        secondary_naces: vec![],
        book_type: BookType::Bilanco,
        entity_type: EntityType::Ltd,
        is_edefter_subject: true,
        fleet_type: FleetType::None,
        is_passenger_car_cap_exempt: false,
        kkeg_policy: KkegExpensePolicy::SubAccount770,
    }
}

fn sample_sahis_company() -> CompanyProfile {
    CompanyProfile {
        vkn: Some(Vkn::parse("4810058590").unwrap()),
        tckn: Some(Tckn::parse("10000000146").unwrap()),
        sgk_workplace_nos: vec![],
        primary_nace: "62.01.01".to_string(),
        secondary_naces: vec![],
        book_type: BookType::Isletme,
        entity_type: EntityType::Sahis,
        is_edefter_subject: false,
        fleet_type: FleetType::None,
        is_passenger_car_cap_exempt: false,
        kkeg_policy: KkegExpensePolicy::SubAccount770,
    }
}

#[test]
fn parses_multi_vat_and_tevkifat_purchase_invoice() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
    <cbc:UBLVersionID>2.1</cbc:UBLVersionID>
    <cbc:ID>ABC2026000000123</cbc:ID>
    <cbc:UUID>11111111-2222-3333-4444-555555555555</cbc:UUID>
    <cbc:IssueDate>2026-03-15</cbc:IssueDate>
    <cbc:InvoiceTypeCode>TEVKIFAT</cbc:InvoiceTypeCode>
    <cbc:DocumentCurrencyCode>TRY</cbc:DocumentCurrencyCode>
    <cac:AccountingSupplierParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="MERSISNO">0123456789012345</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyIdentification>
                <cbc:ID schemeID="VKN">4810058581</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyName>
                <cbc:Name>ANADOLU YAZILIM VE DANISMANLIK A.S.</cbc:Name>
            </cac:PartyName>
        </cac:Party>
    </cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="VKN">4810058590</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyName>
                <cbc:Name>MUHASIP BILISIM LTD. STI.</cbc:Name>
            </cac:PartyName>
        </cac:Party>
    </cac:AccountingCustomerParty>
    <cac:LegalMonetaryTotal>
        <cbc:LineExtensionAmount currencyID="TRY">3000.00</cbc:LineExtensionAmount>
        <cbc:TaxExclusiveAmount currencyID="TRY">3000.00</cbc:TaxExclusiveAmount>
        <cbc:TaxInclusiveAmount currencyID="TRY">3500.00</cbc:TaxInclusiveAmount>
        <cbc:PayableAmount currencyID="TRY">3300.00</cbc:PayableAmount>
    </cac:LegalMonetaryTotal>
    <cac:InvoiceLine>
        <cbc:ID>1</cbc:ID>
        <cbc:InvoicedQuantity unitCode="C62">2</cbc:InvoicedQuantity>
        <cbc:LineExtensionAmount currencyID="TRY">1000.00</cbc:LineExtensionAmount>
        <cac:TaxTotal>
            <cbc:TaxAmount currencyID="TRY">100.00</cbc:TaxAmount>
            <cac:TaxSubtotal>
                <cbc:TaxableAmount currencyID="TRY">1000.00</cbc:TaxableAmount>
                <cbc:TaxAmount currencyID="TRY">100.00</cbc:TaxAmount>
                <cbc:Percent>10</cbc:Percent>
                <cac:TaxCategory>
                    <cac:TaxScheme>
                        <cbc:Name>KDV</cbc:Name>
                        <cbc:TaxTypeCode>0015</cbc:TaxTypeCode>
                    </cac:TaxScheme>
                </cac:TaxCategory>
            </cac:TaxSubtotal>
        </cac:TaxTotal>
        <cac:Item>
            <cbc:Name>Bulut Sunucu Bakim Hizmeti</cbc:Name>
        </cac:Item>
        <cac:Price>
            <cbc:PriceAmount currencyID="TRY">500.00</cbc:PriceAmount>
        </cac:Price>
    </cac:InvoiceLine>
    <cac:InvoiceLine>
        <cbc:ID>2</cbc:ID>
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
</Invoice>
"#;

    let company = sample_ltd_company();
    let doc = parse_ubl_tr_invoice(xml.as_bytes(), &company).expect("should parse valid UBL-TR");

    assert_eq!(doc.doc_type, DocumentType::UblInvoice);
    assert_eq!(doc.lifecycle_status, InvoiceLifecycleStatus::Active);
    assert_eq!(doc.payment_method, PaymentMethod::OpenAccount);
    assert_eq!(
        doc.ettn.as_deref(),
        Some("11111111-2222-3333-4444-555555555555")
    );
    assert_eq!(doc.doc_no.as_deref(), Some("ABC2026000000123"));
    assert_eq!(
        doc.document_date,
        NaiveDate::from_ymd_opt(2026, 3, 15).unwrap()
    );
    assert_eq!(doc.direction, DocumentDirection::Purchase);
    assert_eq!(doc.currency, "TRY");
    assert_eq!(doc.fx_rate, None);
    assert_eq!(doc.counterparty_vkn.as_deref(), Some("4810058581"));
    assert_eq!(
        doc.counterparty_name.as_deref(),
        Some("ANADOLU YAZILIM VE DANISMANLIK A.S.")
    );
    assert_eq!(doc.total_payable, dec("3300.00"));

    assert_eq!(doc.lines.len(), 2);

    let l1 = &doc.lines[0];
    assert_eq!(l1.line_no, 1);
    assert_eq!(l1.description, "Bulut Sunucu Bakim Hizmeti");
    assert_eq!(l1.quantity, dec("2"));
    assert_eq!(l1.unit_price, dec("500.00"));
    assert_eq!(l1.line_extension_amount, dec("1000.00"));
    assert_eq!(l1.vat_rate, dec("0.10"));
    assert_eq!(l1.vat_amount, dec("100.00"));
    assert_eq!(l1.tevkifat_ratio, None);
    assert_eq!(l1.tevkifat_amount, dec("0"));

    let l2 = &doc.lines[1];
    assert_eq!(l2.line_no, 2);
    assert_eq!(l2.description, "Ozel Yazilim Gelistirme Hizmeti");
    assert_eq!(l2.quantity, dec("1"));
    assert_eq!(l2.unit_price, dec("2000.00"));
    assert_eq!(l2.line_extension_amount, dec("2000.00"));
    assert_eq!(l2.vat_rate, dec("0.20"));
    assert_eq!(l2.vat_amount, dec("400.00"));
    assert_eq!(l2.tevkifat_ratio, Some((5, 10)));
    assert_eq!(l2.tevkifat_amount, dec("200.00"));
}

#[test]
fn parses_sales_return_invoice() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
    <cbc:ID>IAD2026000000009</cbc:ID>
    <cbc:UUID>aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee</cbc:UUID>
    <cbc:IssueDate>2026-04-02</cbc:IssueDate>
    <cbc:InvoiceTypeCode>IADE</cbc:InvoiceTypeCode>
    <cbc:DocumentCurrencyCode>USD</cbc:DocumentCurrencyCode>
    <cac:PricingExchangeRate>
        <cbc:SourceCurrencyCode>USD</cbc:SourceCurrencyCode>
        <cbc:TargetCurrencyCode>TRY</cbc:TargetCurrencyCode>
        <cbc:CalculationRate>36.45</cbc:CalculationRate>
    </cac:PricingExchangeRate>
    <cac:AccountingSupplierParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="VKN">4810058590</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyName>
                <cbc:Name>MUHASIP BILISIM LTD. STI.</cbc:Name>
            </cac:PartyName>
        </cac:Party>
    </cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="TCKN">19090909018</cbc:ID>
            </cac:PartyIdentification>
            <cac:Person>
                <cbc:FirstName>AHMET</cbc:FirstName>
                <cbc:FamilyName>YILMAZ</cbc:FamilyName>
            </cac:Person>
        </cac:Party>
    </cac:AccountingCustomerParty>
    <cac:LegalMonetaryTotal>
        <cbc:PayableAmount currencyID="USD">120.00</cbc:PayableAmount>
    </cac:LegalMonetaryTotal>
    <cac:InvoiceLine>
        <cbc:ID>1</cbc:ID>
        <cbc:InvoicedQuantity unitCode="C62">1</cbc:InvoicedQuantity>
        <cbc:LineExtensionAmount currencyID="USD">100.00</cbc:LineExtensionAmount>
        <cac:TaxTotal>
            <cac:TaxSubtotal>
                <cbc:TaxAmount currencyID="USD">20.00</cbc:TaxAmount>
                <cbc:Percent>20</cbc:Percent>
                <cac:TaxCategory>
                    <cac:TaxScheme>
                        <cbc:TaxTypeCode>0015</cbc:TaxTypeCode>
                    </cac:TaxScheme>
                </cac:TaxCategory>
            </cac:TaxSubtotal>
        </cac:TaxTotal>
        <cac:Item>
            <cbc:Name>Lisans Iadesi</cbc:Name>
        </cac:Item>
        <cac:Price>
            <cbc:PriceAmount currencyID="USD">100.00</cbc:PriceAmount>
        </cac:Price>
    </cac:InvoiceLine>
</Invoice>
"#;

    let company = sample_ltd_company();
    let doc = parse_ubl_tr_invoice(xml.as_bytes(), &company).expect("should parse return invoice");

    assert_eq!(doc.direction, DocumentDirection::SaleReturn);
    assert_eq!(doc.currency, "USD");
    assert_eq!(doc.fx_rate, Some(dec("36.45")));
    assert_eq!(doc.counterparty_vkn.as_deref(), Some("19090909018"));
    assert_eq!(doc.counterparty_name.as_deref(), Some("AHMET YILMAZ"));
    assert_eq!(doc.total_payable, dec("120.00"));
}

#[test]
fn sahis_company_matches_tckn_and_rejects_wrong_company() {
    let company = sample_sahis_company();

    let tckn_invoice = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
    <cbc:ID>SHS2026000000001</cbc:ID>
    <cbc:UUID>99999999-8888-7777-6666-555555555555</cbc:UUID>
    <cbc:IssueDate>2026-05-10</cbc:IssueDate>
    <cbc:InvoiceTypeCode>SATIS</cbc:InvoiceTypeCode>
    <cac:AccountingSupplierParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="VKN">4810058581</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyName>
                <cbc:Name>TEDARIKCI A.S.</cbc:Name>
            </cac:PartyName>
        </cac:Party>
    </cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="TCKN">10000000146</cbc:ID>
            </cac:PartyIdentification>
            <cac:Person>
                <cbc:FirstName>MEHMET</cbc:FirstName>
                <cbc:FamilyName>KAYA</cbc:FamilyName>
            </cac:Person>
        </cac:Party>
    </cac:AccountingCustomerParty>
    <cac:LegalMonetaryTotal>
        <cbc:PayableAmount currencyID="TRY">1200.00</cbc:PayableAmount>
    </cac:LegalMonetaryTotal>
    <cac:InvoiceLine>
        <cbc:ID>1</cbc:ID>
        <cbc:InvoicedQuantity>1</cbc:InvoicedQuantity>
        <cbc:LineExtensionAmount>1000.00</cbc:LineExtensionAmount>
        <cac:TaxTotal>
            <cac:TaxSubtotal>
                <cbc:TaxAmount>200.00</cbc:TaxAmount>
                <cbc:Percent>20</cbc:Percent>
            </cac:TaxSubtotal>
        </cac:TaxTotal>
        <cac:Item>
            <cbc:Name>Ofis Malzemesi</cbc:Name>
        </cac:Item>
        <cac:Price>
            <cbc:PriceAmount>1000.00</cbc:PriceAmount>
        </cac:Price>
    </cac:InvoiceLine>
</Invoice>
"#;

    let doc = parse_ubl_tr_invoice(tckn_invoice.as_bytes(), &company)
        .expect("sahis company with both VKN and TCKN must accept invoice addressed to TCKN");
    assert_eq!(doc.direction, DocumentDirection::Purchase);
    assert_eq!(doc.counterparty_vkn.as_deref(), Some("4810058581"));

    let wrong_company_invoice = tckn_invoice.replace("10000000146", "1234567890");
    let err = parse_ubl_tr_invoice(wrong_company_invoice.as_bytes(), &company)
        .expect_err("unrelated VKN must be rejected");
    assert!(
        matches!(err, ParserError::WrongCompanyVkn { .. }),
        "expected WrongCompanyVkn, got {err:?}"
    );
}

#[test]
fn extracts_vergi_levhasi_fields_and_nace() {
    let text = r#"
T.C.
HAZİNE VE MALİYE BAKANLIĞI
GELİR İDARESİ BAŞKANLIĞI
VERGİ LEVHASI

VERGİ DAİRESİ : KADIKÖY VERGİ DAİRESİ
VERGİ KİMLİK NO : 4810058590
TİCARET UNVANI : MUHASİP BİLİŞİM TEKNOLOJİLERİ LİMİTED ŞİRKETİ
İŞE BAŞLAMA TARİHİ : 01.01.2020
ANA FAALİYET KODU VE ADI : 62.01.01 - BİLGİSAYAR PROGRAMLAMA FAALİYETLERİ
TAKVİM YILI : 2025
MATRAH : 1.250.000,00 TL
"#;

    let parsed = parse_vergi_levhasi_text(text).expect("should extract Vergi Levhasi fields");
    assert_eq!(
        parsed,
        TaxCertificateData {
            vkn_or_tckn: "4810058590".to_string(),
            title: "MUHASİP BİLİŞİM TEKNOLOJİLERİ LİMİTED ŞİRKETİ".to_string(),
            tax_office: "KADIKÖY VERGİ DAİRESİ".to_string(),
            primary_nace_code: "62.01.01".to_string(),
            tax_year: Some(2025),
        }
    );

    // Also verify sahis şirketi format (T.C. KİMLİK NO + ADI SOYADI, multiline, no tax year)
    let sahis_text = r#"
VERGİ DAİRESİ
BEŞİKTAŞ VERGİ DAİRESİ
T.C. KİMLİK NO 10000000146
ADI SOYADI : AYŞE DEMİR
FAALİYET KODU: 70.22.02 - İŞLETME VE DİĞER İDARİ DANIŞMANLIK
"#;
    let sahis_parsed =
        parse_vergi_levhasi_text(sahis_text).expect("should extract sahis Vergi Levhasi");
    assert_eq!(
        sahis_parsed,
        TaxCertificateData {
            vkn_or_tckn: "10000000146".to_string(),
            title: "AYŞE DEMİR".to_string(),
            tax_office: "BEŞİKTAŞ VERGİ DAİRESİ".to_string(),
            primary_nace_code: "70.22.02".to_string(),
            tax_year: None,
        }
    );

    // Missing required NACE code returns ParserError::MissingField
    let missing_nace = "VERGİ DAİRESİ : KADIKÖY\nVERGİ KİMLİK NO : 4810058590\nTİCARET UNVANI : TEST LTD.";
    assert!(matches!(
        parse_vergi_levhasi_text(missing_nace),
        Err(ParserError::MissingField(_))
    ));
}

#[test]
fn okc_receipt_without_buyer_vkn_passes_ownership_check_and_ubl_mismatch_fails() {
    let company = sample_ltd_company();
    let okc_doc = NormalizedDocument {
        id: Uuid::new_v4(),
        ettn: None,
        doc_no: Some("FIS-000123".to_string()),
        doc_type: DocumentType::OkcReceipt,
        document_date: NaiveDate::from_ymd_opt(2026, 3, 20).unwrap(),
        direction: DocumentDirection::Purchase,
        lifecycle_status: InvoiceLifecycleStatus::Active,
        payment_method: PaymentMethod::CompanyCard,
        currency: "TRY".to_string(),
        fx_rate: None,
        counterparty_vkn: Some("3230512384".to_string()),
        counterparty_name: Some("OPET PETROLCULUK A.S.".to_string()),
        lines: vec![],
        total_payable: dec("1500.00"),
    };

    assert_eq!(
        validate_document_ownership(&okc_doc, None, Some("3230512384"), &company),
        Ok(())
    );

    let ubl_doc = NormalizedDocument {
        doc_type: DocumentType::UblInvoice,
        ..okc_doc
    };
    assert!(matches!(
        validate_document_ownership(&ubl_doc, Some("1111111111"), Some("3230512384"), &company),
        Err(ParserError::WrongCompanyVkn { .. })
    ));
    assert_eq!(
        validate_document_ownership(&ubl_doc, Some("4810058590"), Some("3230512384"), &company),
        Ok(())
    );
}
