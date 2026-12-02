use chrono::NaiveDate;
use muhasip_domain::{
    BookType, CompanyProfile, DocumentDirection, DocumentType, EntityType, FleetType,
    InvoiceLifecycleStatus, KkegExpensePolicy, NormalizedDocument, NormalizedLine, PaymentMethod,
    Vkn,
};
use muhasip_ledger::{
    build_single_entry_records, summarize_single_entry_period, DefterBeyanCategory, LedgerError,
    SingleEntryKind, SingleEntryOutcome, SingleEntryRecord,
};
use muhasip_rules::{ClassifiedLine, ExpensePolicy};
use rust_decimal::Decimal;
use std::str::FromStr;
use uuid::Uuid;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

fn company_with_book(book_type: BookType) -> CompanyProfile {
    CompanyProfile {
        vkn: Some(Vkn::parse("1234567890").unwrap()),
        tckn: None,
        sgk_workplace_nos: vec![],
        primary_nace: "69.20".to_string(),
        secondary_naces: vec![],
        book_type,
        entity_type: EntityType::Sahis,
        is_edefter_subject: false,
        fleet_type: FleetType::PassengerOnly,
        is_passenger_car_cap_exempt: false,
        kkeg_policy: KkegExpensePolicy::SubAccount770,
    }
}

fn sample_doc(
    direction: DocumentDirection,
    document_date: NaiveDate,
    currency: &str,
    fx_rate: Option<Decimal>,
    description: &str,
    base: Decimal,
    vat: Decimal,
) -> NormalizedDocument {
    NormalizedDocument {
        id: Uuid::new_v4(),
        ettn: Some("ETTN-SE-001".to_string()),
        doc_no: Some("SE2026000001".to_string()),
        doc_type: DocumentType::UblInvoice,
        document_date,
        direction,
        lifecycle_status: InvoiceLifecycleStatus::Active,
        payment_method: PaymentMethod::Bank,
        currency: currency.to_string(),
        fx_rate,
        counterparty_vkn: Some("3230512384".to_string()),
        counterparty_name: Some("Opet Petrolculuk A.S.".to_string()),
        lines: vec![NormalizedLine {
            line_no: 1,
            description: description.to_string(),
            quantity: dec("1"),
            unit_price: base,
            line_extension_amount: base,
            vat_rate: dec("0.20"),
            vat_amount: vat,
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: false,
        }],
        total_payable: base + vat,
    }
}

#[test]
fn isletme_books_fuel_with_70_30_split_and_exact_kurus() {
    let company = company_with_book(BookType::Isletme);
    let doc_date = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
    let posting_date = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
    let doc = sample_doc(
        DocumentDirection::Purchase,
        doc_date,
        "TRY",
        None,
        "MOTORIN AKARYAKIT",
        dec("100.01"),
        dec("20.00"),
    );

    let lines = vec![ClassifiedLine {
        line_no: 1,
        description: "MOTORIN AKARYAKIT".to_string(),
        target_account: "770.03".to_string(),
        kkeg_account: Some("770.99".to_string()),
        expense_policy: ExpensePolicy::PassengerCar7030,
        line_extension_amount: dec("100.01"),
        vat_rate: dec("0.20"),
        vat_amount: dec("20.00"),
        tevkifat_ratio: None,
        tevkifat_amount: Decimal::ZERO,
        vat2_pending_payment: false,
        emit_memo_950_951: true,
        deductible_ratio: dec("0.70"),
        kkeg_ratio: dec("0.30"),
        confidence: dec("1.00"),
    }];

    // Isletme uses accrual basis: record_date = posting_date even when payment_date is None
    let outcome = build_single_entry_records(&doc, &lines, &company, posting_date, None)
        .expect("isletme booking should succeed");

    let records = match outcome {
        SingleEntryOutcome::Booked(recs) => recs,
        SingleEntryOutcome::PendingCashSettlement { .. } => {
            panic!("Isletme Defteri must book on accrual basis, not defer")
        }
    };

    assert_eq!(records.len(), 1);
    let rec = &records[0];
    assert_eq!(rec.document_id, doc.id);
    assert_eq!(rec.book_type, BookType::Isletme);
    assert_eq!(rec.kind, SingleEntryKind::Expense);
    assert_eq!(rec.category, DefterBeyanCategory::AkaryakitGideri);
    assert_eq!(rec.document_date, doc_date);
    assert_eq!(rec.record_date, posting_date);
    assert_eq!(rec.net_deductible_try, dec("70.01"));
    assert_eq!(rec.vat_deductible_try, dec("14.00"));
    assert_eq!(rec.kkeg_try, dec("36.00"));
    assert_eq!(rec.vat2_pending_try, Decimal::ZERO);
    assert_eq!(rec.counterparty_vkn.as_deref(), Some("3230512384"));
}

#[test]
fn serbest_meslek_defers_unpaid_document_until_cash_date() {
    let company = company_with_book(BookType::SerbestMeslek);
    let doc_date = NaiveDate::from_ymd_opt(2026, 3, 28).unwrap();
    let posting_date = NaiveDate::from_ymd_opt(2026, 3, 28).unwrap();
    let payment_date = NaiveDate::from_ymd_opt(2026, 4, 12).unwrap();

    let doc = sample_doc(
        DocumentDirection::Sale,
        doc_date,
        "TRY",
        None,
        "Hukuk Danismanlik Hizmeti",
        dec("10000.00"),
        dec("2000.00"),
    );

    let lines = vec![ClassifiedLine {
        line_no: 1,
        description: "Hukuk Danismanlik Hizmeti".to_string(),
        target_account: "600.01".to_string(),
        kkeg_account: None,
        expense_policy: ExpensePolicy::FullDeductible,
        line_extension_amount: dec("10000.00"),
        vat_rate: dec("0.20"),
        vat_amount: dec("2000.00"),
        tevkifat_ratio: None,
        tevkifat_amount: Decimal::ZERO,
        vat2_pending_payment: false,
        emit_memo_950_951: false,
        deductible_ratio: Decimal::ONE,
        kkeg_ratio: Decimal::ZERO,
        confidence: dec("1.00"),
    }];

    // GVK md. 67: unpaid Serbest Meslek document must NOT be booked yet
    let unpaid = build_single_entry_records(&doc, &lines, &company, posting_date, None)
        .expect("unpaid check should return PendingCashSettlement");
    match unpaid {
        SingleEntryOutcome::PendingCashSettlement {
            document_id,
            reason,
        } => {
            assert_eq!(document_id, doc.id);
            assert!(!reason.trim().is_empty());
        }
        SingleEntryOutcome::Booked(_) => {
            panic!("unpaid SerbestMeslek document must not be booked")
        }
    }

    // Once payment_date is supplied, book with record_date == payment_date
    let paid = build_single_entry_records(&doc, &lines, &company, posting_date, Some(payment_date))
        .expect("paid SerbestMeslek document should book");
    let records = match paid {
        SingleEntryOutcome::Booked(recs) => recs,
        SingleEntryOutcome::PendingCashSettlement { .. } => {
            panic!("paid SerbestMeslek document should not be deferred")
        }
    };

    assert_eq!(records.len(), 1);
    let rec = &records[0];
    assert_eq!(rec.book_type, BookType::SerbestMeslek);
    assert_eq!(rec.kind, SingleEntryKind::Income);
    assert_eq!(rec.category, DefterBeyanCategory::SerbestMeslekKazanci);
    assert_eq!(rec.document_date, doc_date);
    assert_eq!(rec.record_date, payment_date);
    assert_eq!(rec.net_deductible_try, dec("10000.00"));
    assert_eq!(rec.vat_deductible_try, dec("2000.00"));
}

#[test]
fn bilanco_company_rejected_by_single_entry_builder() {
    let company = company_with_book(BookType::Bilanco);
    let doc_date = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
    let doc = sample_doc(
        DocumentDirection::Purchase,
        doc_date,
        "TRY",
        None,
        "Kirtasiye Malzemesi",
        dec("500.00"),
        dec("100.00"),
    );

    let lines = vec![ClassifiedLine {
        line_no: 1,
        description: "Kirtasiye Malzemesi".to_string(),
        target_account: "770.01".to_string(),
        kkeg_account: None,
        expense_policy: ExpensePolicy::FullDeductible,
        line_extension_amount: dec("500.00"),
        vat_rate: dec("0.20"),
        vat_amount: dec("100.00"),
        tevkifat_ratio: None,
        tevkifat_amount: Decimal::ZERO,
        vat2_pending_payment: false,
        emit_memo_950_951: false,
        deductible_ratio: Decimal::ONE,
        kkeg_ratio: Decimal::ZERO,
        confidence: dec("1.00"),
    }];

    let err = build_single_entry_records(&doc, &lines, &company, doc_date, None)
        .expect_err("Bilanco company must be rejected by single-entry engine");
    assert_eq!(err, LedgerError::UnsupportedBookType(BookType::Bilanco));
}

#[test]
fn period_summary_computes_exact_profit_and_vat() {
    let d = NaiveDate::from_ymd_opt(2026, 3, 10).unwrap();
    let records = vec![
        SingleEntryRecord {
            id: Uuid::new_v4(),
            document_id: Uuid::new_v4(),
            book_type: BookType::Isletme,
            kind: SingleEntryKind::Income,
            category: DefterBeyanCategory::MalSatisi,
            document_date: d,
            record_date: d,
            description: "Mal Satisi".to_string(),
            net_deductible_try: dec("5000.00"),
            vat_rate: dec("0.20"),
            vat_deductible_try: dec("1000.00"),
            vat2_pending_try: Decimal::ZERO,
            kkeg_try: Decimal::ZERO,
            withholding_stopaj_try: Decimal::ZERO,
            counterparty_vkn: None,
        },
        SingleEntryRecord {
            id: Uuid::new_v4(),
            document_id: Uuid::new_v4(),
            book_type: BookType::Isletme,
            kind: SingleEntryKind::Expense,
            category: DefterBeyanCategory::AkaryakitGideri,
            document_date: d,
            record_date: d,
            description: "Motorin".to_string(),
            net_deductible_try: dec("70.01"),
            vat_rate: dec("0.20"),
            vat_deductible_try: dec("14.00"),
            vat2_pending_try: Decimal::ZERO,
            kkeg_try: dec("36.00"),
            withholding_stopaj_try: Decimal::ZERO,
            counterparty_vkn: None,
        },
        SingleEntryRecord {
            id: Uuid::new_v4(),
            document_id: Uuid::new_v4(),
            book_type: BookType::Isletme,
            kind: SingleEntryKind::Expense,
            category: DefterBeyanCategory::GenelGider,
            document_date: d,
            record_date: d,
            description: "Temizlik Hizmeti (Tevkifatli)".to_string(),
            net_deductible_try: dec("1000.00"),
            vat_rate: dec("0.20"),
            vat_deductible_try: dec("20.00"),
            vat2_pending_try: dec("180.00"),
            kkeg_try: Decimal::ZERO,
            withholding_stopaj_try: Decimal::ZERO,
            counterparty_vkn: None,
        },
    ];

    let summary = summarize_single_entry_period(&records);
    assert_eq!(summary.total_income_try, dec("5000.00"));
    assert_eq!(summary.total_deductible_expense_try, dec("1070.01"));
    assert_eq!(summary.total_kkeg_try, dec("36.00"));
    assert_eq!(summary.total_vat_output_try, dec("1000.00"));
    assert_eq!(summary.total_vat_input_try, dec("34.00"));
    assert_eq!(summary.total_vat2_pending_try, dec("180.00"));
    assert_eq!(
        summary.net_profit_try,
        summary.total_income_try - summary.total_deductible_expense_try
    );
    assert_eq!(summary.net_profit_try, dec("3929.99"));
}

#[test]
fn isletme_purchase_with_kdv2_tevkifat_tracks_vat2_pending() {
    let company = company_with_book(BookType::Isletme);
    let d = NaiveDate::from_ymd_opt(2026, 3, 18).unwrap();
    let doc = sample_doc(
        DocumentDirection::Purchase,
        d,
        "TRY",
        None,
        "Guvenlik Hizmeti",
        dec("1000.00"),
        dec("200.00"),
    );

    let lines = vec![ClassifiedLine {
        line_no: 1,
        description: "Guvenlik Hizmeti".to_string(),
        target_account: "770.05".to_string(),
        kkeg_account: None,
        expense_policy: ExpensePolicy::FullDeductible,
        line_extension_amount: dec("1000.00"),
        vat_rate: dec("0.20"),
        vat_amount: dec("200.00"),
        tevkifat_ratio: Some((9, 10)),
        tevkifat_amount: dec("180.00"),
        vat2_pending_payment: true,
        emit_memo_950_951: false,
        deductible_ratio: Decimal::ONE,
        kkeg_ratio: Decimal::ZERO,
        confidence: dec("1.00"),
    }];

    let outcome = build_single_entry_records(&doc, &lines, &company, d, None).unwrap();
    let SingleEntryOutcome::Booked(records) = outcome else {
        panic!("expected Booked");
    };
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].net_deductible_try, dec("1000.00"));
    assert_eq!(records[0].vat_deductible_try, dec("20.00"));
    assert_eq!(records[0].vat2_pending_try, dec("180.00"));
    assert_eq!(records[0].kkeg_try, Decimal::ZERO);
}

#[test]
fn isletme_foreign_currency_converts_to_try_and_rejects_missing_fx() {
    let company = company_with_book(BookType::Isletme);
    let d = NaiveDate::from_ymd_opt(2026, 3, 22).unwrap();

    let missing_fx_doc = sample_doc(
        DocumentDirection::Purchase,
        d,
        "USD",
        None,
        "Cloud Server",
        dec("100.00"),
        Decimal::ZERO,
    );
    let lines = vec![ClassifiedLine {
        line_no: 1,
        description: "Cloud Server".to_string(),
        target_account: "770.10".to_string(),
        kkeg_account: None,
        expense_policy: ExpensePolicy::FullDeductible,
        line_extension_amount: dec("100.00"),
        vat_rate: Decimal::ZERO,
        vat_amount: Decimal::ZERO,
        tevkifat_ratio: None,
        tevkifat_amount: Decimal::ZERO,
        vat2_pending_payment: false,
        emit_memo_950_951: false,
        deductible_ratio: Decimal::ONE,
        kkeg_ratio: Decimal::ZERO,
        confidence: dec("1.00"),
    }];

    let err = build_single_entry_records(&missing_fx_doc, &lines, &company, d, None).unwrap_err();
    assert_eq!(err, LedgerError::MissingFxRate("USD".to_string()));

    let fx_doc = sample_doc(
        DocumentDirection::Purchase,
        d,
        "USD",
        Some(dec("38.50")),
        "Cloud Server",
        dec("100.00"),
        Decimal::ZERO,
    );
    let SingleEntryOutcome::Booked(records) =
        build_single_entry_records(&fx_doc, &lines, &company, d, None).unwrap()
    else {
        panic!("expected Booked");
    };
    assert_eq!(records[0].net_deductible_try, dec("3850.00"));
}
