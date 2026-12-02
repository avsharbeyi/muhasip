use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};
use chrono::NaiveDate;
use muhasip_export::{
    export_indirilecek_kdv_xlsx, export_yuklenilen_kdv_xlsx,
    extract_indirilecek_kdv_rows_from_vouchers, IndirilecekKdvRow, YuklenilenKdvRow,
};
use muhasip_ledger::{ApprovalStatus, JournalEntry, JournalLine};
use rust_decimal::Decimal;
use uuid::Uuid;

fn dec(val: i64, scale: u32) -> Decimal {
    Decimal::new(val, scale)
}

fn cell_str(cell: Option<&Data>) -> String {
    match cell {
        Some(Data::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

fn cell_num(cell: Option<&Data>) -> f64 {
    match cell {
        Some(Data::Float(v)) => *v,
        Some(Data::Int(v)) => *v as f64,
        other => panic!("expected numeric cell, got {other:?}"),
    }
}

#[test]
fn indirilecek_kdv_xlsx_roundtrip_has_gib_headers_and_totals() {
    let rows = vec![
        IndirilecekKdvRow {
            invoice_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
            invoice_no: "ABC2026000000101".to_string(),
            seller_title: "Anadolu Celik A.S.".to_string(),
            seller_vkn: "1234567890".to_string(),
            item_description: "Hammadde Alimi".to_string(),
            net_amount_try: dec(1000000, 2), // 10000.00
            vat_amount_try: dec(200000, 2),  // 2000.00
            period: "2026-03".to_string(),
        },
        IndirilecekKdvRow {
            invoice_date: NaiveDate::from_ymd_opt(2026, 3, 22).unwrap(),
            invoice_no: "XYZ2026000000202".to_string(),
            seller_title: "Marmara Lojistik Ltd.".to_string(),
            seller_vkn: "9876543210".to_string(),
            item_description: "Nakliye Hizmeti".to_string(),
            net_amount_try: dec(500050, 2), // 5000.50
            vat_amount_try: dec(100010, 2), // 1000.10
            period: "2026-03".to_string(),
        },
    ];

    let bytes = export_indirilecek_kdv_xlsx(&rows).expect("xlsx generation should succeed");
    assert!(!bytes.is_empty());

    let mut workbook: Xlsx<_> =
        Xlsx::new(Cursor::new(bytes)).expect("calamine should open generated indirilecek xlsx");
    let sheet_names = workbook.sheet_names();
    assert_eq!(sheet_names.len(), 1);

    let range = workbook
        .worksheet_range(&sheet_names[0])
        .expect("sheet range should load");
    assert_eq!(range.height(), 3); // 1 header + 2 rows
    assert_eq!(range.width(), 10);

    let expected_headers = [
        "SiraNo",
        "FaturaTarihi",
        "FaturaSeriSira",
        "SaticiUnvani",
        "SaticiVkn",
        "MalHizmetCinsi",
        "KdvHaricTutar",
        "KdvTutari",
        "ToplamTutar",
        "Donem",
    ];
    for (col, expected) in expected_headers.iter().enumerate() {
        assert_eq!(cell_str(range.get((0, col))), *expected);
    }

    // Row 1
    assert!((cell_num(range.get((1, 0))) - 1.0).abs() < 1e-6);
    assert_eq!(cell_str(range.get((1, 1))), "15.03.2026");
    assert_eq!(cell_str(range.get((1, 2))), "ABC2026000000101");
    assert_eq!(cell_str(range.get((1, 3))), "Anadolu Celik A.S.");
    assert_eq!(cell_str(range.get((1, 4))), "1234567890");
    assert_eq!(cell_str(range.get((1, 5))), "Hammadde Alimi");
    assert!((cell_num(range.get((1, 6))) - 10000.00).abs() < 1e-6);
    assert!((cell_num(range.get((1, 7))) - 2000.00).abs() < 1e-6);
    assert!((cell_num(range.get((1, 8))) - 12000.00).abs() < 1e-6);
    assert_eq!(cell_str(range.get((1, 9))), "2026-03");

    // Row 2
    assert!((cell_num(range.get((2, 0))) - 2.0).abs() < 1e-6);
    assert!((cell_num(range.get((2, 8))) - 6000.60).abs() < 1e-6);
}

#[test]
fn yuklenilen_kdv_xlsx_flags_statutory_cap_breach_and_roundtrips() {
    let rows = vec![
        YuklenilenKdvRow {
            invoice_date: NaiveDate::from_ymd_opt(2026, 3, 5).unwrap(),
            invoice_no: "YUK2026000000001".to_string(),
            seller_title: "Ege Tekstil A.S.".to_string(),
            seller_vkn: "1112223334".to_string(),
            item_description: "Ihracat Kumas".to_string(),
            net_amount_try: dec(8000000, 2), // 80,000.00
            total_vat_try: dec(1600000, 2),  // 16,000.00
            loaded_vat_try: dec(1500000, 2), // 15,000.00
            period: "2026-03".to_string(),
        },
        YuklenilenKdvRow {
            invoice_date: NaiveDate::from_ymd_opt(2026, 3, 10).unwrap(),
            invoice_no: "YUK2026000000002".to_string(),
            seller_title: "Bursa Ambalaj Ltd.".to_string(),
            seller_vkn: "5556667778".to_string(),
            item_description: "Koli ve Etiket".to_string(),
            net_amount_try: dec(4000000, 2), // 40,000.00
            total_vat_try: dec(800000, 2),   // 8,000.00
            loaded_vat_try: dec(700000, 2),  // 7,000.00
            period: "2026-03".to_string(),
        },
    ];

    // Total loaded VAT = 22,000.00; export sales = 100,000.00 * 0.20 = 20,000.00 cap -> exceeds by 2,000.00
    let export = export_yuklenilen_kdv_xlsx(&rows, dec(10000000, 2), dec(20, 2))
        .expect("yuklenilen xlsx should succeed");

    assert_eq!(export.total_loaded_vat_try, dec(2200000, 2));
    assert_eq!(export.statutory_cap_try, dec(2000000, 2));
    assert!(export.exceeds_statutory_cap);
    assert_eq!(export.excess_amount_try, dec(200000, 2));
    assert_eq!(export.row_count, 2);

    let mut workbook: Xlsx<_> =
        Xlsx::new(Cursor::new(export.bytes)).expect("calamine should open yuklenilen xlsx");
    let sheet_names = workbook.sheet_names();
    let range = workbook
        .worksheet_range(&sheet_names[0])
        .expect("sheet range should load");
    assert_eq!(range.height(), 3);
    assert_eq!(range.width(), 10);
    assert_eq!(cell_str(range.get((0, 8))), "YuklenilenKdvTutari");
    assert!((cell_num(range.get((1, 8))) - 15000.00).abs() < 1e-6);
    assert!((cell_num(range.get((2, 8))) - 7000.00).abs() < 1e-6);

    // Within statutory cap: export sales = 150,000.00 * 0.20 = 30,000.00 >= 22,000.00
    let within_cap = export_yuklenilen_kdv_xlsx(&rows, dec(15000000, 2), dec(20, 2))
        .expect("yuklenilen xlsx within cap should succeed");
    assert!(!within_cap.exceeds_statutory_cap);
    assert_eq!(within_cap.excess_amount_try, Decimal::ZERO);
}

#[test]
fn extract_indirilecek_kdv_from_vouchers_excludes_191_90_and_memo_accounts() {
    let entry_regular = JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: NaiveDate::from_ymd_opt(2026, 3, 18).unwrap(),
        posting_date: NaiveDate::from_ymd_opt(2026, 3, 18).unwrap(),
        entry_version: 1,
        approval_status: ApprovalStatus::Approved,
        description: "Ofis Malzemesi Alimi 1234567890".to_string(),
        lines: vec![
            JournalLine {
                account_code: "770.01".to_string(),
                description: "Kirtasiye".to_string(),
                debit_try: dec(100000, 2),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "191.20".to_string(),
                description: "Indirilecek KDV %20".to_string(),
                debit_try: dec(20000, 2),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            // 7491 Sayili Kanun pending KDV-2 MUST be excluded!
            JournalLine {
                account_code: "191.90".to_string(),
                description: "Odenmemis KDV-2 Bekleyen".to_string(),
                debit_try: dec(9000, 2),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            // Memo account carrying 191 prefix MUST also be excluded!
            JournalLine {
                account_code: "191.20".to_string(),
                description: "Nazim KDV Satiri".to_string(),
                debit_try: dec(5000, 2),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: true,
            },
            JournalLine {
                account_code: "320.01".to_string(),
                description: "Yildiz Kirtasiye Ltd.".to_string(),
                debit_try: Decimal::ZERO,
                credit_try: dec(129000, 2),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
        ],
    };

    let extracted = extract_indirilecek_kdv_rows_from_vouchers(&[entry_regular]);
    assert_eq!(extracted.len(), 1);
    let row = &extracted[0];
    assert_eq!(row.vat_amount_try, dec(20000, 2));
    assert_eq!(row.net_amount_try, dec(100000, 2));
    assert_eq!(row.period, "2026-03");
    assert_eq!(row.seller_vkn, "1234567890");
    assert_eq!(row.seller_title, "Yildiz Kirtasiye Ltd.");
}
