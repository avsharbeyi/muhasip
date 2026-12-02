use std::collections::HashSet;
use std::io::{Cursor, Write};
use std::path::Path;
use std::str::FromStr;

use calamine::{Data, Reader, Xlsx};
use chrono::NaiveDate;
use encoding_rs::WINDOWS_1254;
use muhasip_domain::{
    BookType, CompanyProfile, DocumentDirection, EntityType, FleetType, KkegExpensePolicy, Vkn,
};
use muhasip_export::{
    ExportAdapter, ExportError, LucaExportAdapter, PreFlightValidator,
};
use muhasip_ledger::{build_tdhp_voucher, CounterpartyAccounts};
use muhasip_parsers::{
    parse_luca_account_plan_csv, parse_ubl_tr_invoice, parse_vergi_levhasi_text,
    unpack_zip_safely, ZipLimits,
};
use muhasip_rules::{
    ClassificationMemoryRule, ExpensePolicy, MemoryMatchScope, MemoryStore, NaceRuleSet,
    RuleEngine, RuleOutcome,
};
use muhasip_tax_params::TaxParamRegistry;
use rust_decimal::Decimal;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

fn cell_to_decimal_2dp(cell: &Data) -> Decimal {
    match cell {
        Data::Float(v) => Decimal::from_f64_retain(*v)
            .expect("finite decimal from xlsx cell")
            .round_dp(2),
        Data::Int(v) => Decimal::from(*v),
        Data::String(s) => Decimal::from_str(s.trim())
            .expect("valid decimal string")
            .round_dp(2),
        other => panic!("unexpected numeric cell type: {other:?}"),
    }
}

fn build_in_memory_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        for (name, data) in entries {
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            writer.start_file(*name, options).expect("start zip entry");
            writer.write_all(data).expect("write zip entry");
        }
        writer.finish().expect("finish zip archive");
    }
    cursor.into_inner()
}

#[test]
fn e2e_vergi_levhasi_to_luca_xlsx_pipeline() {
    // 1. Parse Turkish Vergi Levhası text (62.01.01 Software NACE, valid 10-digit VKN)
    let vergi_levhasi_text = "\
T.C.
HAZİNE VE MALİYE BAKANLIĞI
GELİR İDARESİ BAŞKANLIĞI
VERGİ LEVHASI
VERGİ DAİRESİ: KADIKÖY VERGİ DAİRESİ
VERGİ KİMLİK NO: 4810058590
TİCARET ÜNVANI: MUHASİP YAZILIM TEKNOLOJİLERİ LTD. ŞTİ.
TAKVİM YILI: 2026
ANA FAALİYET KODU VE ADI: 62.01.01 - BİLGİSAYAR PROGRAMLAMA FAALİYETLERİ
";

    let cert =
        parse_vergi_levhasi_text(vergi_levhasi_text).expect("should parse Vergi Levhası text");
    assert_eq!(cert.vkn_or_tckn, "4810058590");
    assert_eq!(cert.primary_nace_code, "62.01.01");
    assert_eq!(cert.tax_year, Some(2026));

    let company = CompanyProfile {
        vkn: Some(Vkn::parse(&cert.vkn_or_tckn).expect("valid 10-digit VKN")),
        tckn: None,
        sgk_workplace_nos: vec![],
        primary_nace: cert.primary_nace_code,
        secondary_naces: vec![],
        book_type: BookType::Bilanco,
        entity_type: EntityType::Ltd,
        is_edefter_subject: true,
        fleet_type: FleetType::PassengerOnly,
        is_passenger_car_cap_exempt: false,
        kkeg_policy: KkegExpensePolicy::SubAccount689,
    };

    // 2. Load real workspace tax-data/ (effective_2026_01_01.toml & nace_rules.toml)
    let tax_data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tax-data");
    let tax_registry = TaxParamRegistry::load_from_dir(&tax_data_dir)
        .expect("should load workspace tax-data/ snapshots");
    let nace_rules = NaceRuleSet::load_from_file(&tax_data_dir.join("nace_rules.toml"))
        .expect("should load workspace tax-data/nace_rules.toml");
    let engine = RuleEngine::new(nace_rules);

    // Register a company-level memory rule for the consulting vendor so both
    // NaceRuleSet (Invoice 1 -> 770) and MemoryStore (Invoice 2 -> 770.05) are exercised.
    let mut memory = MemoryStore::new(vec!["1111111111".to_string()]);
    memory
        .register_rule(ClassificationMemoryRule {
            direction: DocumentDirection::Purchase,
            counterparty_vkn: "4810058581".to_string(),
            match_scope: MemoryMatchScope::VknAndItem,
            item_pattern: Some("danışmanlık".to_string()),
            target_account: "770.05".to_string(),
            expense_policy: ExpensePolicy::FullDeductible,
        })
        .expect("register consulting vendor memory rule");

    // 3. Parse CP1254-encoded Luca Chart of Accounts CSV
    let luca_csv_utf8 = "\
KOD;AD;
191.10;İndirilecek KDV %10;
191.20;İndirilecek KDV %20;
191.90;Ödeme Şartlı KDV-2 (7491 SK);
320.01;Satıcılar;
360.01;Ödenecek KDV-2 Tevkifat;
689.01;Diğer Olağandışı Gider ve Zararlar (KKEG);
770;Genel Yönetim Giderleri;
770.01;Akaryakıt Giderleri;
770.05;Danışmanlık Hizmet Giderleri;
950.01;Kanunen Kabul Edilmeyen Giderler (Nazım Borç);
951.01;Kanunen Kabul Edilmeyen Giderler (Nazım Alacak);
";
    let (luca_csv_cp1254, _, had_unmappable) = WINDOWS_1254.encode(luca_csv_utf8);
    assert!(!had_unmappable, "Luca CSV must encode cleanly to CP1254");

    let company_accounts =
        parse_luca_account_plan_csv(&luca_csv_cp1254).expect("should parse CP1254 Luca CSV");
    assert_eq!(company_accounts.len(), 11);
    assert!(
        company_accounts
            .iter()
            .any(|a| a.account_code == "191.90" && a.name.contains("Ödeme Şartlı")),
        "Turkish CP1254 characters should decode cleanly"
    );

    // 4. Build in-memory ZIP archive containing 2 UBL-TR XML invoices dated in 2026
    // Invoice 1: Fuel purchase (100.01 TRY + 20% VAT = 20.00 TRY -> 70/30 split + kuruş rounding + 950.01/951.01)
    let fuel_invoice_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
    <cbc:UBLVersionID>2.1</cbc:UBLVersionID>
    <cbc:ID>AKY2026000000001</cbc:ID>
    <cbc:UUID>11111111-aaaa-4444-8888-111111111111</cbc:UUID>
    <cbc:IssueDate>2026-03-10</cbc:IssueDate>
    <cbc:InvoiceTypeCode>SATIS</cbc:InvoiceTypeCode>
    <cbc:DocumentCurrencyCode>TRY</cbc:DocumentCurrencyCode>
    <cac:AccountingSupplierParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="VKN">1111111111</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyName>
                <cbc:Name>ANADOLU PETROL AKARYAKIT A.S.</cbc:Name>
            </cac:PartyName>
        </cac:Party>
    </cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="VKN">4810058590</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyName>
                <cbc:Name>MUHASİP YAZILIM TEKNOLOJİLERİ LTD. ŞTİ.</cbc:Name>
            </cac:PartyName>
        </cac:Party>
    </cac:AccountingCustomerParty>
    <cac:LegalMonetaryTotal>
        <cbc:LineExtensionAmount currencyID="TRY">100.01</cbc:LineExtensionAmount>
        <cbc:TaxExclusiveAmount currencyID="TRY">100.01</cbc:TaxExclusiveAmount>
        <cbc:TaxInclusiveAmount currencyID="TRY">120.01</cbc:TaxInclusiveAmount>
        <cbc:PayableAmount currencyID="TRY">120.01</cbc:PayableAmount>
    </cac:LegalMonetaryTotal>
    <cac:InvoiceLine>
        <cbc:ID>1</cbc:ID>
        <cbc:InvoicedQuantity unitCode="LTR">2.5</cbc:InvoicedQuantity>
        <cbc:LineExtensionAmount currencyID="TRY">100.01</cbc:LineExtensionAmount>
        <cac:TaxTotal>
            <cbc:TaxAmount currencyID="TRY">20.00</cbc:TaxAmount>
            <cac:TaxSubtotal>
                <cbc:TaxableAmount currencyID="TRY">100.01</cbc:TaxableAmount>
                <cbc:TaxAmount currencyID="TRY">20.00</cbc:TaxAmount>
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
            <cbc:Name>Akaryakıt Motorin</cbc:Name>
        </cac:Item>
        <cac:Price>
            <cbc:PriceAmount currencyID="TRY">40.004</cbc:PriceAmount>
        </cac:Price>
    </cac:InvoiceLine>
</Invoice>
"#;

    // Invoice 2: Tevkifatlı consulting purchase (1000.00 TRY + 20% VAT = 200.00 TRY, 5/10 tevkifat = 100.00 TRY)
    let consulting_invoice_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
    <cbc:UBLVersionID>2.1</cbc:UBLVersionID>
    <cbc:ID>DNS2026000000002</cbc:ID>
    <cbc:UUID>22222222-bbbb-4444-8888-222222222222</cbc:UUID>
    <cbc:IssueDate>2026-03-12</cbc:IssueDate>
    <cbc:InvoiceTypeCode>TEVKIFAT</cbc:InvoiceTypeCode>
    <cbc:DocumentCurrencyCode>TRY</cbc:DocumentCurrencyCode>
    <cac:AccountingSupplierParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="VKN">4810058581</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyName>
                <cbc:Name>BOSPHORUS DANIŞMANLIK A.Ş.</cbc:Name>
            </cac:PartyName>
        </cac:Party>
    </cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty>
        <cac:Party>
            <cac:PartyIdentification>
                <cbc:ID schemeID="VKN">4810058590</cbc:ID>
            </cac:PartyIdentification>
            <cac:PartyName>
                <cbc:Name>MUHASİP YAZILIM TEKNOLOJİLERİ LTD. ŞTİ.</cbc:Name>
            </cac:PartyName>
        </cac:Party>
    </cac:AccountingCustomerParty>
    <cac:LegalMonetaryTotal>
        <cbc:LineExtensionAmount currencyID="TRY">1000.00</cbc:LineExtensionAmount>
        <cbc:TaxExclusiveAmount currencyID="TRY">1000.00</cbc:TaxExclusiveAmount>
        <cbc:TaxInclusiveAmount currencyID="TRY">1200.00</cbc:TaxInclusiveAmount>
        <cbc:PayableAmount currencyID="TRY">1100.00</cbc:PayableAmount>
    </cac:LegalMonetaryTotal>
    <cac:InvoiceLine>
        <cbc:ID>1</cbc:ID>
        <cbc:InvoicedQuantity unitCode="C62">1</cbc:InvoicedQuantity>
        <cbc:LineExtensionAmount currencyID="TRY">1000.00</cbc:LineExtensionAmount>
        <cac:TaxTotal>
            <cbc:TaxAmount currencyID="TRY">200.00</cbc:TaxAmount>
            <cac:TaxSubtotal>
                <cbc:TaxableAmount currencyID="TRY">1000.00</cbc:TaxableAmount>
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
        <cac:WithholdingTaxTotal>
            <cbc:TaxAmount currencyID="TRY">100.00</cbc:TaxAmount>
            <cac:TaxSubtotal>
                <cbc:TaxableAmount currencyID="TRY">200.00</cbc:TaxableAmount>
                <cbc:TaxAmount currencyID="TRY">100.00</cbc:TaxAmount>
                <cbc:Percent>50</cbc:Percent>
                <cac:TaxCategory>
                    <cac:TaxScheme>
                        <cbc:Name>KDV Tevkifatı</cbc:Name>
                        <cbc:TaxTypeCode>601</cbc:TaxTypeCode>
                    </cac:TaxScheme>
                </cac:TaxCategory>
            </cac:TaxSubtotal>
        </cac:WithholdingTaxTotal>
        <cac:Item>
            <cbc:Name>Danışmanlık Hizmeti</cbc:Name>
        </cac:Item>
        <cac:Price>
            <cbc:PriceAmount currencyID="TRY">1000.00</cbc:PriceAmount>
        </cac:Price>
    </cac:InvoiceLine>
</Invoice>
"#;

    let zip_bytes = build_in_memory_zip(&[
        ("2026-03/01_fuel_invoice.xml", fuel_invoice_xml.as_bytes()),
        (
            "2026-03/02_consulting_tevkifat.xml",
            consulting_invoice_xml.as_bytes(),
        ),
    ]);

    // 5. Unpack ZIP -> parse UBL-TR -> classify -> build TDHP vouchers -> Pre-Flight -> export Luca XLSX
    let extracted_files =
        unpack_zip_safely(&zip_bytes, ZipLimits::default()).expect("should unpack ZIP safely");
    assert_eq!(extracted_files.len(), 2);

    let counterparty_accounts = CounterpartyAccounts::default();
    let posting_date = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
    let mut vouchers = Vec::with_capacity(extracted_files.len());

    for file in &extracted_files {
        let doc = parse_ubl_tr_invoice(&file.bytes, &company)
            .unwrap_or_else(|e| panic!("failed to parse {}: {e}", file.path));
        let tax_params = tax_registry
            .resolve_for_date(doc.document_date)
            .expect("should resolve 2026 tax parameters");

        let classified = match engine.classify(&doc, &company, tax_params, &memory) {
            RuleOutcome::Resolved(lines) => lines,
            RuleOutcome::NeedsAiClassification(prompt) => {
                panic!("expected deterministic RuleOutcome::Resolved, got AI prompt: {prompt:?}")
            }
        };

        let voucher = build_tdhp_voucher(
            &doc,
            &classified,
            &company,
            posting_date,
            &counterparty_accounts,
        )
        .expect("should build balanced TDHP voucher");
        vouchers.push(voucher);
    }

    assert_eq!(vouchers.len(), 2);

    // Pre-Flight Phase 1 validation under e-Defter rules
    let preflight_report =
        PreFlightValidator::validate_phase1(&vouchers, &company_accounts, company.is_edefter_subject);
    assert!(
        preflight_report.is_valid(),
        "Pre-Flight validation should pass with zero errors, got: {:?}",
        preflight_report.issues
    );

    // Export Luca XLSX
    let adapter = LucaExportAdapter;
    let export_output = adapter
        .export(&vouchers, &[])
        .expect("Luca XLSX export should succeed");
    assert!(export_output.filename.ends_with(".xlsx"));
    assert_eq!(export_output.exported_entries.len(), 2);
    assert!(export_output.warnings.is_empty());

    // 6. Read generated XLSX bytes back with calamine and verify accounting invariants
    let cursor = Cursor::new(export_output.bytes);
    let mut workbook: Xlsx<_> =
        calamine::open_workbook_from_rs(cursor).expect("calamine should open generated xlsx");

    let sheet_names = workbook.sheet_names().to_vec();
    assert!(!sheet_names.is_empty());
    let range = workbook
        .worksheet_range(&sheet_names[0])
        .expect("first worksheet should be readable");

    assert_eq!(range.width(), 8);
    // 1 header + 7 lines (fuel: 5 real + 2 memo) + 5 lines (consulting: 5 real) = 13 rows
    assert_eq!(range.height(), 13);

    // Exact header row
    let headers: Vec<String> = (0..8)
        .map(|col| range.get_value((0, col)).unwrap().to_string())
        .collect();
    assert_eq!(
        headers,
        vec![
            "FisNo",
            "Tarih",
            "BelgeTarihi",
            "HesapKodu",
            "Aciklama",
            "Borc",
            "Alacak",
            "Nazim",
        ]
    );

    let mut account_codes: HashSet<String> = HashSet::new();
    let mut real_debit_sum = Decimal::ZERO;
    let mut real_credit_sum = Decimal::ZERO;
    let mut memo_debit_sum = Decimal::ZERO;
    let mut memo_credit_sum = Decimal::ZERO;

    for row in 1..range.height() as u32 {
        let account_code = range.get_value((row, 3)).unwrap().to_string();
        let borc = cell_to_decimal_2dp(range.get_value((row, 5)).unwrap());
        let alacak = cell_to_decimal_2dp(range.get_value((row, 6)).unwrap());
        let nazim = range.get_value((row, 7)).unwrap().to_string();

        account_codes.insert(account_code);

        if nazim == "E" {
            memo_debit_sum += borc;
            memo_credit_sum += alacak;
        } else {
            assert_eq!(nazim, "H", "unexpected Nazim flag at row {row}");
            real_debit_sum += borc;
            real_credit_sum += alacak;
        }
    }

    // Presence of 770.*, 689.01, 191.20, 191.90, 360.01, 320.01, 950.01, 951.01
    assert!(
        account_codes.iter().any(|c| c.starts_with("770.")),
        "expected a 770.* account code in XLSX, got: {account_codes:?}"
    );
    for expected_code in [
        "770",
        "770.05",
        "689.01",
        "191.20",
        "191.90",
        "360.01",
        "320.01",
        "950.01",
        "951.01",
    ] {
        assert!(
            account_codes.contains(expected_code),
            "missing expected account code '{expected_code}' in XLSX, got: {account_codes:?}"
        );
    }

    // Exact SUM(Borc) == SUM(Alacak) separately for real ("H") and memo ("E") rows
    // Real: Invoice 1 (120.01) + Invoice 2 (1200.00) = 1320.01 TRY
    assert_eq!(real_debit_sum, real_credit_sum);
    assert_eq!(real_debit_sum, dec("1320.01"));

    // Memo: Invoice 1 KKEG (30.00 base + 6.00 VAT = 36.00 TRY)
    assert_eq!(memo_debit_sum, memo_credit_sum);
    assert_eq!(memo_debit_sum, dec("36.00"));

    // 7. Delta-only idempotency: re-exporting same 2 entries returns NoEntriesToExport
    let reexport_err = adapter
        .export(&vouchers, &export_output.exported_entries)
        .expect_err("re-exporting identical entries must return NoEntriesToExport");
    assert_eq!(reexport_err, ExportError::NoEntriesToExport);
}
