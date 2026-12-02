use chrono::NaiveDate;
use encoding_rs::WINDOWS_1254;
use muhasip_parsers::{
    parse_bank_statement_csv, parse_bank_statement_excel, parse_bank_statement_mt940,
    BankTxnDirection,
};
use rust_decimal::Decimal;
use rust_xlsxwriter::Workbook;
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

#[test]
fn parses_cp1254_turkish_bank_csv_with_explicit_direction_and_signed_amounts() {
    let csv_unicode = concat!(
        "Tarih;Açıklama;Tutar;Yön;VKN;Referans\r\n",
        "15.03.2026;Üye İşyeri POS Tahsilatı;12.450,75;Alacak;;POS-001\r\n",
        "15.03.2026;EFT Ücreti ve Havale Masrafı;24,50;Borç;;FEE-002\r\n",
        "16.03.2026;Tedarikçi Ödemesi;-3.200,00;;1234567890;EFT-003\r\n",
        "16.03.2026;Müşteri Havalesi;5.000,00;;9876543210;\r\n",
    );
    let (encoded, _, had_errors) = WINDOWS_1254.encode(csv_unicode);
    assert!(!had_errors);

    let txns = parse_bank_statement_csv(&encoded).expect("CP1254 CSV should parse");
    assert_eq!(txns.len(), 4);

    assert_eq!(txns[0].txn_date, NaiveDate::from_ymd_opt(2026, 3, 15).unwrap());
    assert_eq!(txns[0].description, "Üye İşyeri POS Tahsilatı");
    assert_eq!(txns[0].amount_try, dec("12450.75"));
    assert_eq!(txns[0].direction, BankTxnDirection::Inflow);
    assert_eq!(txns[0].counterparty_vkn, None);
    assert_eq!(txns[0].reference.as_deref(), Some("POS-001"));

    assert_eq!(txns[1].txn_date, NaiveDate::from_ymd_opt(2026, 3, 15).unwrap());
    assert_eq!(txns[1].description, "EFT Ücreti ve Havale Masrafı");
    assert_eq!(txns[1].amount_try, dec("24.50"));
    assert_eq!(txns[1].direction, BankTxnDirection::Outflow);

    assert_eq!(txns[2].txn_date, NaiveDate::from_ymd_opt(2026, 3, 16).unwrap());
    assert_eq!(txns[2].amount_try, dec("3200.00"));
    assert_eq!(txns[2].direction, BankTxnDirection::Outflow);
    assert_eq!(txns[2].counterparty_vkn.as_deref(), Some("1234567890"));
    assert_eq!(txns[2].reference.as_deref(), Some("EFT-003"));

    assert_eq!(txns[3].txn_date, NaiveDate::from_ymd_opt(2026, 3, 16).unwrap());
    assert_eq!(txns[3].amount_try, dec("5000.00"));
    assert_eq!(txns[3].direction, BankTxnDirection::Inflow);
    assert_eq!(txns[3].counterparty_vkn.as_deref(), Some("9876543210"));
}

#[test]
fn parses_mt940_statement_lines_61_and_86_with_c_d_and_vkn() {
    let mt940 = concat!(
        ":20:STMT20260315\r\n",
        ":25:TR330006100519786457841326\r\n",
        ":28C:00012/001\r\n",
        ":60F:C260315TRY10000,00\r\n",
        ":61:2603150315C4500,50NTRFPOS12345\r\n",
        ":86:POS UYE ISYERI TAHSILATI\r\n",
        "GUN SONU AKTARIMI\r\n",
        ":61:2603160316D1250,25NCHGCOMM99\r\n",
        ":86:SGK PRIM ODEMESI VKN:1112223334\r\n",
        ":62F:C260316TRY13250,25\r\n",
    );

    let txns = parse_bank_statement_mt940(mt940.as_bytes()).expect("MT940 should parse");
    assert_eq!(txns.len(), 2);

    assert_eq!(txns[0].txn_date, NaiveDate::from_ymd_opt(2026, 3, 15).unwrap());
    assert_eq!(txns[0].direction, BankTxnDirection::Inflow);
    assert_eq!(txns[0].amount_try, dec("4500.50"));
    assert!(txns[0].description.contains("POS UYE ISYERI TAHSILATI"));
    assert!(txns[0].description.contains("GUN SONU AKTARIMI"));
    assert!(txns[0].reference.as_deref().unwrap_or("").contains("POS12345"));

    assert_eq!(txns[1].txn_date, NaiveDate::from_ymd_opt(2026, 3, 16).unwrap());
    assert_eq!(txns[1].direction, BankTxnDirection::Outflow);
    assert_eq!(txns[1].amount_try, dec("1250.25"));
    assert_eq!(txns[1].counterparty_vkn.as_deref(), Some("1112223334"));
}

#[test]
fn parses_excel_xlsx_bank_statement_roundtrip_with_exact_decimal() {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();

    sheet.write_string(0, 0, "Tarih").unwrap();
    sheet.write_string(0, 1, "Aciklama").unwrap();
    sheet.write_string(0, 2, "Tutar").unwrap();
    sheet.write_string(0, 3, "Yon").unwrap();
    sheet.write_string(0, 4, "Vkn").unwrap();

    sheet.write_string(1, 0, "2026-03-15").unwrap();
    sheet.write_string(1, 1, "POS Tahsilati").unwrap();
    sheet.write_number(1, 2, 1234.56).unwrap();
    sheet.write_string(1, 3, "C").unwrap();

    sheet.write_string(2, 0, "16.03.2026").unwrap();
    sheet.write_string(2, 1, "GIB KDV Odemesi").unwrap();
    sheet.write_number(2, 2, -890.15).unwrap();
    sheet.write_string(2, 3, "").unwrap();
    sheet.write_string(2, 4, "5556667778").unwrap();

    let bytes = workbook.save_to_buffer().expect("xlsx buffer");
    let txns = parse_bank_statement_excel(&bytes).expect("XLSX should parse");
    assert_eq!(txns.len(), 2);

    assert_eq!(txns[0].txn_date, NaiveDate::from_ymd_opt(2026, 3, 15).unwrap());
    assert_eq!(txns[0].amount_try, dec("1234.56"));
    assert_eq!(txns[0].direction, BankTxnDirection::Inflow);
    assert_eq!(txns[0].description, "POS Tahsilati");

    assert_eq!(txns[1].txn_date, NaiveDate::from_ymd_opt(2026, 3, 16).unwrap());
    assert_eq!(txns[1].amount_try, dec("890.15"));
    assert_eq!(txns[1].direction, BankTxnDirection::Outflow);
    assert_eq!(txns[1].counterparty_vkn.as_deref(), Some("5556667778"));
}
