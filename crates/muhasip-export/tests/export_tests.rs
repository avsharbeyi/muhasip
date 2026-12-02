use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};
use chrono::NaiveDate;
use encoding_rs::WINDOWS_1254;
use muhasip_domain::{AccountSource, CompanyAccount};
use muhasip_export::{
    ExportAdapter, ExportError, ExportedEntryRef, LucaExportAdapter, PreFlightSeverity,
    PreFlightValidator,
};
use muhasip_ledger::{ApprovalStatus, JournalEntry, JournalLine};
use rust_decimal::Decimal;
use uuid::Uuid;

fn make_account(code: &str, name: &str) -> CompanyAccount {
    let root_code = code.split('.').next().unwrap_or(code).to_string();
    CompanyAccount {
        root_code,
        account_code: code.to_string(),
        name: name.to_string(),
        counterparty_vkn: None,
        source: AccountSource::LucaDefaultTemplate,
    }
}

fn default_accounts() -> Vec<CompanyAccount> {
    vec![
        make_account("770.01", "Genel Yonetim Giderleri"),
        make_account("191.20", "Indirilecek KDV %20"),
        make_account("320.01", "Saticilar"),
        make_account("950.01", "KKEG Nazim Borc"),
        make_account("951.01", "KKEG Nazim Alacak"),
    ]
}

fn make_balanced_entry(
    entry_id: Uuid,
    doc_id: Uuid,
    version: u32,
    description: &str,
    expense_account: &str,
    include_memo: bool,
) -> JournalEntry {
    let mut lines = vec![
        JournalLine {
            account_code: expense_account.to_string(),
            description: description.to_string(),
            debit_try: Decimal::new(100000, 2), // 1000.00
            credit_try: Decimal::ZERO,
            orig_currency: None,
            orig_amount: None,
            fx_rate: None,
            is_memo_account: false,
        },
        JournalLine {
            account_code: "191.20".to_string(),
            description: format!("{description} KDV"),
            debit_try: Decimal::new(20000, 2), // 200.00
            credit_try: Decimal::ZERO,
            orig_currency: None,
            orig_amount: None,
            fx_rate: None,
            is_memo_account: false,
        },
        JournalLine {
            account_code: "320.01".to_string(),
            description: format!("{description} Satici"),
            debit_try: Decimal::ZERO,
            credit_try: Decimal::new(120000, 2), // 1200.00
            orig_currency: None,
            orig_amount: None,
            fx_rate: None,
            is_memo_account: false,
        },
    ];

    if include_memo {
        lines.push(JournalLine {
            account_code: "950.01".to_string(),
            description: "KKEG Nazim Borc".to_string(),
            debit_try: Decimal::new(30000, 2), // 300.00
            credit_try: Decimal::ZERO,
            orig_currency: None,
            orig_amount: None,
            fx_rate: None,
            is_memo_account: true,
        });
        lines.push(JournalLine {
            account_code: "951.01".to_string(),
            description: "KKEG Nazim Alacak".to_string(),
            debit_try: Decimal::ZERO,
            credit_try: Decimal::new(30000, 2), // 300.00
            orig_currency: None,
            orig_amount: None,
            fx_rate: None,
            is_memo_account: true,
        });
    }

    JournalEntry {
        id: entry_id,
        document_id: doc_id,
        document_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        posting_date: NaiveDate::from_ymd_opt(2026, 3, 20).unwrap(),
        entry_version: version,
        approval_status: ApprovalStatus::Approved,
        description: description.to_string(),
        lines,
    }
}

#[test]
fn preflight_rejects_unknown_account_and_edefter_duplicate_document() {
    let accounts = default_accounts();
    let shared_doc_id = Uuid::new_v4();

    // Entry 1 uses an unknown account code "770.99" not in company_accounts
    let entry_unknown_acct = make_balanced_entry(
        Uuid::new_v4(),
        shared_doc_id,
        1,
        "Bilinmeyen hesap fisi",
        "770.99",
        false,
    );

    // Entry 2 shares the same document_id as Entry 1 (violates 1 Source Document = 1 Entry under e-Defter)
    let entry_dup_doc = make_balanced_entry(
        Uuid::new_v4(),
        shared_doc_id,
        1,
        "Ayni belge ikinci fis",
        "770.01",
        false,
    );

    let report =
        PreFlightValidator::validate_phase1(&[entry_unknown_acct.clone(), entry_dup_doc.clone()], &accounts, true);

    assert!(!report.is_valid(), "expected preflight report to be invalid");

    let has_unknown_account = report.issues.iter().any(|i| {
        i.entry_id == entry_unknown_acct.id
            && i.severity == PreFlightSeverity::Error
            && i.code == "UNKNOWN_ACCOUNT_CODE"
    });
    assert!(
        has_unknown_account,
        "expected UNKNOWN_ACCOUNT_CODE error for entry_unknown_acct, got: {:?}",
        report.issues
    );

    let has_edefter_dup = report.issues.iter().any(|i| {
        i.entry_id == entry_dup_doc.id
            && i.severity == PreFlightSeverity::Error
            && i.code == "EDEFTER_DUPLICATE_DOCUMENT"
    });
    assert!(
        has_edefter_dup,
        "expected EDEFTER_DUPLICATE_DOCUMENT error when is_edefter=true, got: {:?}",
        report.issues
    );

    // When is_edefter = false, duplicate document_id should NOT trigger EDEFTER_DUPLICATE_DOCUMENT
    let valid_entry_1 = make_balanced_entry(
        Uuid::new_v4(),
        shared_doc_id,
        1,
        "Fis 1",
        "770.01",
        false,
    );
    let valid_entry_2 = make_balanced_entry(
        Uuid::new_v4(),
        shared_doc_id,
        1,
        "Fis 2",
        "770.01",
        false,
    );
    let non_edefter_report =
        PreFlightValidator::validate_phase1(&[valid_entry_1, valid_entry_2], &accounts, false);
    assert!(
        non_edefter_report.is_valid(),
        "expected duplicate document_id to be allowed when is_edefter=false, got: {:?}",
        non_edefter_report.issues
    );
}

#[test]
fn luca_delta_reexport_skips_unchanged_and_warns_modified() {
    let entry1_id = Uuid::new_v4();
    let entry2_id = Uuid::new_v4();
    let entry3_id = Uuid::new_v4();

    let entry1 = make_balanced_entry(entry1_id, Uuid::new_v4(), 1, "Unchanged v1", "770.01", false);
    let entry2 = make_balanced_entry(entry2_id, Uuid::new_v4(), 2, "Modified v2", "770.01", false);
    let entry3 = make_balanced_entry(entry3_id, Uuid::new_v4(), 1, "Brand new v1", "770.01", false);

    let prev_exported = vec![
        ExportedEntryRef {
            journal_entry_id: entry1_id,
            entry_version: 1,
        },
        ExportedEntryRef {
            journal_entry_id: entry2_id,
            entry_version: 1,
        },
    ];

    let adapter = LucaExportAdapter;
    let output = adapter
        .export(&[entry1, entry2, entry3], &prev_exported)
        .expect("delta export should succeed");

    // Only Entry 2 (v2) and Entry 3 (v1) should be exported; Entry 1 (v1) skipped.
    assert_eq!(output.exported_entries.len(), 2);
    assert_eq!(
        output.exported_entries,
        vec![
            ExportedEntryRef {
                journal_entry_id: entry2_id,
                entry_version: 2,
            },
            ExportedEntryRef {
                journal_entry_id: entry3_id,
                entry_version: 1,
            },
        ]
    );

    // Exactly one ModifiedAlreadyExported warning for Entry 2
    assert_eq!(output.warnings.len(), 1);
    assert_eq!(output.warnings[0].journal_entry_id, entry2_id);
    assert_eq!(output.warnings[0].code, "ModifiedAlreadyExported");

    // Re-exporting when all entries are already exported at same version returns NoEntriesToExport
    let err = adapter
        .export(
            &[make_balanced_entry(
                entry1_id,
                Uuid::new_v4(),
                1,
                "Unchanged v1",
                "770.01",
                false,
            )],
            &prev_exported,
        )
        .unwrap_err();
    assert!(matches!(err, ExportError::NoEntriesToExport));
}

#[test]
fn luca_xlsx_roundtrip_verified_with_calamine() {
    let entry = make_balanced_entry(
        Uuid::new_v4(),
        Uuid::new_v4(),
        1,
        "Ofis kira gideri",
        "770.01",
        true,
    );

    let adapter = LucaExportAdapter;
    let output = adapter
        .export(&[entry], &[])
        .expect("xlsx export should succeed");
    assert!(output.filename.ends_with(".xlsx"));
    assert!(!output.bytes.is_empty());

    let cursor = Cursor::new(output.bytes);
    let mut workbook: Xlsx<_> =
        calamine::open_workbook_from_rs(cursor).expect("calamine should open generated xlsx");

    let sheet_names = workbook.sheet_names().to_vec();
    assert!(!sheet_names.is_empty());

    let range = workbook
        .worksheet_range(&sheet_names[0])
        .expect("first worksheet should be readable");

    // 1 header row + 5 journal lines (3 real + 2 memo) = 6 rows
    assert_eq!(range.height(), 6);
    assert_eq!(range.width(), 8);

    // Verify exact header row
    let headers: Vec<String> = (0..8)
        .map(|c| range.get_value((0, c)).unwrap().to_string())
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

    // Verify dates, account codes, Nazim flags, and TRY debit == credit totals (pure Decimal)
    let mut real_debit = Decimal::ZERO;
    let mut real_credit = Decimal::ZERO;
    let mut memo_debit = Decimal::ZERO;
    let mut memo_credit = Decimal::ZERO;
    let mut account_codes = Vec::new();

    for row in 1..6 {
        assert_eq!(range.get_value((row, 1)).unwrap().to_string(), "20.03.2026");
        assert_eq!(range.get_value((row, 2)).unwrap().to_string(), "15.03.2026");

        let acct = range.get_value((row, 3)).unwrap().to_string();
        account_codes.push(acct);

        let borc = match range.get_value((row, 5)).unwrap() {
            Data::Float(v) => Decimal::from_f64_retain(*v).unwrap().round_dp(2),
            Data::Int(v) => Decimal::from(*v),
            other => panic!("unexpected Borc cell type: {other:?}"),
        };
        let alacak = match range.get_value((row, 6)).unwrap() {
            Data::Float(v) => Decimal::from_f64_retain(*v).unwrap().round_dp(2),
            Data::Int(v) => Decimal::from(*v),
            other => panic!("unexpected Alacak cell type: {other:?}"),
        };
        let nazim = range.get_value((row, 7)).unwrap().to_string();

        if nazim == "E" {
            memo_debit += borc;
            memo_credit += alacak;
        } else {
            assert_eq!(nazim, "H");
            real_debit += borc;
            real_credit += alacak;
        }
    }

    assert_eq!(
        account_codes,
        vec!["770.01", "191.20", "320.01", "950.01", "951.01"]
    );
    assert_eq!(real_debit, Decimal::new(120000, 2));
    assert_eq!(real_credit, Decimal::new(120000, 2));
    assert_eq!(memo_debit, Decimal::new(30000, 2));
    assert_eq!(memo_credit, Decimal::new(30000, 2));
}

#[test]
fn luca_csv_cp1254_encodes_turkish_characters_cleanly() {
    let turkish_desc = "Şirket Öğle Yemeği Fişi - ÇĞİÖŞÜ çğıöşü";
    let entry = make_balanced_entry(
        Uuid::new_v4(),
        Uuid::new_v4(),
        1,
        turkish_desc,
        "770.01",
        false,
    );

    let adapter = LucaExportAdapter;
    let output = adapter
        .export_csv_cp1254(&[entry], &[])
        .expect("cp1254 csv export should succeed");

    assert!(output.filename.ends_with(".csv"));
    assert!(!output.bytes.is_empty());

    // Decode back via WINDOWS_1254 and verify zero malformed/unmappable replacements
    let (decoded, _, had_errors) = WINDOWS_1254.decode(&output.bytes);
    assert!(!had_errors, "CP1254 decoding had errors");

    let lines: Vec<&str> = decoded.lines().collect();
    // 1 header + 3 real lines
    assert_eq!(lines.len(), 4);
    assert_eq!(
        lines[0],
        "FisNo;Tarih;BelgeTarihi;HesapKodu;Aciklama;Borc;Alacak;Nazim"
    );
    assert!(
        lines[1].contains(turkish_desc),
        "decoded CP1254 line should preserve Turkish characters, got: {}",
        lines[1]
    );
    assert!(lines[1].contains("20.03.2026"));
    assert!(lines[1].contains("15.03.2026"));
    assert!(lines[1].ends_with(";H"));
}

#[test]
fn preflight_validates_balance_empty_fields_and_ignores_cumulative_cash() {
    let mut accounts = default_accounts();
    accounts.push(make_account("100.01", "Merkez Kasa"));

    // Unbalanced voucher with empty entry description, empty line description, and empty account code
    let bad_entry = JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        posting_date: NaiveDate::from_ymd_opt(2026, 3, 20).unwrap(),
        entry_version: 1,
        approval_status: ApprovalStatus::Draft,
        description: "   ".to_string(),
        lines: vec![
            JournalLine {
                account_code: "".to_string(),
                description: "".to_string(),
                debit_try: Decimal::new(50000, 2),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "320.01".to_string(),
                description: "Satici".to_string(),
                debit_try: Decimal::ZERO,
                credit_try: Decimal::new(40000, 2),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
        ],
    };

    let report = PreFlightValidator::validate_phase1(&[bad_entry], &accounts, true);
    assert!(!report.is_valid());
    let codes: Vec<&str> = report.issues.iter().map(|i| i.code.as_str()).collect();
    assert!(codes.contains(&"UNBALANCED_REAL_LINES"), "got: {codes:?}");
    assert!(codes.contains(&"EMPTY_ENTRY_DESCRIPTION"), "got: {codes:?}");
    assert!(codes.contains(&"EMPTY_LINE_DESCRIPTION"), "got: {codes:?}");
    assert!(codes.contains(&"EMPTY_ACCOUNT_CODE"), "got: {codes:?}");

    // Credit-only cash outflow (would make 100.01 cumulative balance negative if Phase 2 ran)
    // Must pass Phase 1 Pre-Flight cleanly.
    let cash_outflow = JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        posting_date: NaiveDate::from_ymd_opt(2026, 3, 20).unwrap(),
        entry_version: 1,
        approval_status: ApprovalStatus::Approved,
        description: "Nakit odeme".to_string(),
        lines: vec![
            JournalLine {
                account_code: "770.01".to_string(),
                description: "Gider".to_string(),
                debit_try: Decimal::new(10000, 2),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "100.01".to_string(),
                description: "Kasadan odeme".to_string(),
                debit_try: Decimal::ZERO,
                credit_try: Decimal::new(10000, 2),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
        ],
    };

    let cash_report = PreFlightValidator::validate_phase1(&[cash_outflow], &accounts, true);
    assert!(
        cash_report.is_valid(),
        "Phase 1 must not emit cumulative negative cash errors, got: {:?}",
        cash_report.issues
    );
}
