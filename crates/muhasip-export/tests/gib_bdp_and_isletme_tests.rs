use chrono::NaiveDate;
use encoding_rs::WINDOWS_1254;
use muhasip_domain::BookType;
use muhasip_export::{
    compute_kdv1_from_single_entry, compute_kdv1_from_vouchers, compute_kdv2_from_vouchers,
    export_luca_isletme_csv_cp1254, generate_gib_bdp_kdv1_xml, generate_gib_bdp_kdv2_xml,
    BdpTaxpayerInfo, ExportError,
};
use muhasip_ledger::{
    ApprovalStatus, DefterBeyanCategory, JournalEntry, JournalLine, SingleEntryKind,
    SingleEntryRecord,
};
use rust_decimal::Decimal;
use std::str::FromStr;
use uuid::Uuid;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

fn line(account_code: &str, debit: &str, credit: &str, is_memo: bool) -> JournalLine {
    JournalLine {
        account_code: account_code.to_string(),
        description: format!("Line {}", account_code),
        debit_try: dec(debit),
        credit_try: dec(credit),
        orig_currency: None,
        orig_amount: None,
        fx_rate: None,
        is_memo_account: is_memo,
    }
}

fn sample_info(previous_carried_vat: &str) -> BdpTaxpayerInfo {
    BdpTaxpayerInfo {
        vkn_or_tckn: "1234567890".to_string(),
        title: "Atmaca & Ortakları Danışmanlık A.Ş.".to_string(),
        tax_office: "034255".to_string(),
        year: 2026,
        month: 4,
        previous_carried_vat_try: dec(previous_carried_vat),
    }
}

#[test]
fn kdv1_excludes_7491_pending_vat2_and_computes_carried_forward_vat() {
    let date = NaiveDate::from_ymd_opt(2026, 4, 15).unwrap();

    let entries = vec![
        // Sale voucher: 600.01 = 1000.00, 391.20 = 200.00
        JournalEntry {
            id: Uuid::new_v4(),
            document_id: Uuid::new_v4(),
            document_date: date,
            posting_date: date,
            entry_version: 1,
            approval_status: ApprovalStatus::Approved,
            description: "Satış faturası".to_string(),
            lines: vec![
                line("120.01", "1200.00", "0.00", false),
                line("600.01", "0.00", "1000.00", false),
                line("391.20", "0.00", "200.00", false),
            ],
        },
        // Purchase voucher with regular 191.20 = 140.00, 7491 pending KDV-2 191.90 = 100.00,
        // and memo accounts 950/951 (must be ignored in KDV-1).
        JournalEntry {
            id: Uuid::new_v4(),
            document_id: Uuid::new_v4(),
            document_date: date,
            posting_date: date,
            entry_version: 1,
            approval_status: ApprovalStatus::Approved,
            description: "Tevkifatlı alış faturası".to_string(),
            lines: vec![
                line("770.01", "1200.00", "0.00", false),
                line("191.20", "140.00", "0.00", false),
                line("191.90", "100.00", "0.00", false),
                line("320.01", "0.00", "1340.00", false),
                line("360.01", "0.00", "100.00", false),
                line("950.01", "999.00", "0.00", true),
                line("951.01", "0.00", "999.00", true),
            ],
        },
    ];

    let info = sample_info("50.00");
    let summary = compute_kdv1_from_vouchers(&entries, &info);

    assert_eq!(summary.total_taxable_sales_try, dec("1000.00"));
    assert_eq!(summary.calculated_vat_try, dec("200.00"));
    assert_eq!(summary.deductible_vat_try, dec("140.00"));
    assert_eq!(summary.excluded_pending_vat2_try, dec("100.00"));
    assert_eq!(summary.previous_carried_vat_try, dec("50.00"));
    assert_eq!(summary.payable_vat_try, dec("10.00"));
    assert_eq!(summary.carried_forward_vat_try, dec("0.00"));

    let xml_out = generate_gib_bdp_kdv1_xml(&info, &summary).expect("kdv1 xml generation");
    assert!(xml_out.filename.contains("KDV1"));
    assert!(xml_out
        .xml
        .starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(xml_out.xml.contains("<beyanname"));
    assert!(xml_out.xml.contains("KDV1"));
    assert!(xml_out.xml.contains("200.00"));
    assert!(xml_out.xml.contains("140.00"));
    assert!(xml_out.xml.contains("10.00"));
    assert!(xml_out
        .xml
        .contains("Atmaca &amp; Ortakları Danışmanlık A.Ş."));

    // Also verify carried_forward_vat_try > 0 when previous_carried_vat exceeds payable
    let info_carried = sample_info("100.00");
    let carried_summary = compute_kdv1_from_vouchers(&entries, &info_carried);
    assert_eq!(carried_summary.payable_vat_try, dec("0.00"));
    assert_eq!(carried_summary.carried_forward_vat_try, dec("40.00"));
}

#[test]
fn kdv1_from_single_entry_excludes_pending_vat2_and_computes_carried_forward() {
    let date = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    let records = vec![
        SingleEntryRecord {
            id: Uuid::new_v4(),
            document_id: Uuid::new_v4(),
            book_type: BookType::Isletme,
            kind: SingleEntryKind::Income,
            category: DefterBeyanCategory::HizmetGeliri,
            document_date: date,
            record_date: date,
            description: "Hizmet geliri".to_string(),
            net_deductible_try: dec("1000.00"),
            vat_rate: dec("0.20"),
            vat_deductible_try: dec("200.00"),
            vat2_pending_try: dec("0.00"),
            kkeg_try: dec("0.00"),
            withholding_stopaj_try: dec("0.00"),
            counterparty_vkn: Some("1111111111".to_string()),
        },
        SingleEntryRecord {
            id: Uuid::new_v4(),
            document_id: Uuid::new_v4(),
            book_type: BookType::Isletme,
            kind: SingleEntryKind::Expense,
            category: DefterBeyanCategory::GenelGider,
            document_date: date,
            record_date: date,
            description: "Tevkifatlı gider".to_string(),
            net_deductible_try: dec("1200.00"),
            vat_rate: dec("0.20"),
            vat_deductible_try: dec("140.00"),
            vat2_pending_try: dec("100.00"),
            kkeg_try: dec("0.00"),
            withholding_stopaj_try: dec("0.00"),
            counterparty_vkn: Some("2222222222".to_string()),
        },
    ];

    let info = sample_info("50.00");
    let summary = compute_kdv1_from_single_entry(&records, &info);
    assert_eq!(summary.total_taxable_sales_try, dec("1000.00"));
    assert_eq!(summary.calculated_vat_try, dec("200.00"));
    assert_eq!(summary.deductible_vat_try, dec("140.00"));
    assert_eq!(summary.excluded_pending_vat2_try, dec("100.00"));
    assert_eq!(summary.payable_vat_try, dec("10.00"));
    assert_eq!(summary.carried_forward_vat_try, dec("0.00"));
}

#[test]
fn kdv2_aggregates_360_01_withheld_vat_and_generates_bdp_xml() {
    let date = NaiveDate::from_ymd_opt(2026, 4, 18).unwrap();
    let entries = vec![JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: date,
        posting_date: date,
        entry_version: 1,
        approval_status: ApprovalStatus::Approved,
        description: "Tevkifatlı hizmet alımı".to_string(),
        lines: vec![
            line("770.01", "1000.00", "0.00", false),
            line("191.20", "100.00", "0.00", false),
            line("191.90", "100.00", "0.00", false),
            line("320.01", "0.00", "1100.00", false),
            line("360.01", "0.00", "100.00", false),
            line("950.01", "50.00", "0.00", true),
            line("951.01", "0.00", "50.00", true),
        ],
    }];

    let summary = compute_kdv2_from_vouchers(&entries);
    assert_eq!(summary.withheld_vat_payable_try, dec("100.00"));
    assert_eq!(summary.entry_count, 1);

    let info = sample_info("0.00");
    let xml_out = generate_gib_bdp_kdv2_xml(&info, &summary).expect("kdv2 xml generation");
    assert!(xml_out.filename.contains("KDV2"));
    assert!(xml_out
        .xml
        .starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(xml_out.xml.contains("<beyanname"));
    assert!(xml_out.xml.contains("KDV2"));
    assert!(xml_out.xml.contains("100.00"));
}

#[test]
fn luca_isletme_cp1254_csv_roundtrips_turkish_characters() {
    let doc_date = NaiveDate::from_ymd_opt(2026, 4, 10).unwrap();
    let rec_date = NaiveDate::from_ymd_opt(2026, 4, 12).unwrap();

    let records = vec![SingleEntryRecord {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        book_type: BookType::Isletme,
        kind: SingleEntryKind::Expense,
        category: DefterBeyanCategory::AkaryakitGideri,
        document_date: doc_date,
        record_date: rec_date,
        description: "ĞÜŞİÖÇ ğüşiöç Akaryakıt Gideri".to_string(),
        net_deductible_try: dec("700.00"),
        vat_rate: dec("0.20"),
        vat_deductible_try: dec("140.00"),
        vat2_pending_try: dec("0.00"),
        kkeg_try: dec("360.00"),
        withholding_stopaj_try: dec("0.00"),
        counterparty_vkn: Some("9876543210".to_string()),
    }];

    let bytes = export_luca_isletme_csv_cp1254(&records).expect("cp1254 csv export");
    let (decoded, _, had_errors) = WINDOWS_1254.decode(&bytes);
    assert!(!had_errors, "CP1254 decode must not report errors");

    let lines: Vec<&str> = decoded.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0],
        "BelgeTarihi;KayitTarihi;Tur;Kategori;Aciklama;Matrah;KdvOrani;KdvTutari;Kkeg;CariVkn"
    );
    assert!(lines[1].contains("10.04.2026;12.04.2026;"));
    assert!(lines[1].contains("ĞÜŞİÖÇ ğüşiöç Akaryakıt Gideri"));
    assert!(lines[1].contains(";700.00;0.20;140.00;360.00;9876543210"));
}

#[test]
fn luca_isletme_empty_records_returns_no_entries_error() {
    let err = export_luca_isletme_csv_cp1254(&[]).unwrap_err();
    assert_eq!(err, ExportError::NoEntriesToExport);
}
