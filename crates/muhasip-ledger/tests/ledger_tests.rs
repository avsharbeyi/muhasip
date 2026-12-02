use chrono::NaiveDate;
use muhasip_domain::{
    BookType, CompanyProfile, DocumentDirection, DocumentType, EntityType, FleetType,
    InvoiceLifecycleStatus, KkegExpensePolicy, NormalizedDocument, NormalizedLine, PaymentMethod,
    Vkn,
};
use muhasip_ledger::{
    build_tdhp_voucher, calculate_depreciation_schedule, split_ratio_try, verify_voucher_balance,
    ApprovalStatus, CounterpartyAccounts, FixedAssetInput, JournalEntry, JournalLine, LedgerError,
    OtvKdvElection,
};
use muhasip_rules::{ClassifiedLine, ExpensePolicy};
use muhasip_tax_params::TaxParameters;
use rust_decimal::Decimal;
use std::str::FromStr;
use uuid::Uuid;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

fn sample_tax_params_2026() -> TaxParameters {
    TaxParameters {
        effective_from: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        vat_rates: vec![dec("0.01"), dec("0.10"), dec("0.20")],
        passenger_car_deductible_ratio: dec("0.70"),
        passenger_car_kkeg_ratio: dec("0.30"),
        passenger_car_monthly_rent_cap_try: dec("49000"),
        passenger_car_otv_kdv_expense_cap_try: dec("1200000"),
        passenger_car_depr_cap_excl_tax_try: dec("1380000"),
        passenger_car_depr_cap_incl_tax_try: dec("2600000"),
        fixed_asset_direct_expense_limit_try: dec("12000"),
        rent_withholding_rate: dec("0.20"),
        smm_withholding_rate: dec("0.20"),
    }
}

fn sample_company(kkeg_policy: KkegExpensePolicy) -> CompanyProfile {
    CompanyProfile {
        vkn: Some(Vkn::parse("1234567890").unwrap()),
        tckn: None,
        sgk_workplace_nos: vec![],
        primary_nace: "62.01".to_string(),
        secondary_naces: vec![],
        book_type: BookType::Bilanco,
        entity_type: EntityType::Ltd,
        is_edefter_subject: true,
        fleet_type: FleetType::PassengerOnly,
        is_passenger_car_cap_exempt: false,
        kkeg_policy,
    }
}

fn sample_doc(
    direction: DocumentDirection,
    document_date: NaiveDate,
    payment_method: PaymentMethod,
    currency: &str,
    fx_rate: Option<Decimal>,
) -> NormalizedDocument {
    NormalizedDocument {
        id: Uuid::new_v4(),
        ettn: Some("ETTN-LEDGER-001".to_string()),
        doc_no: Some("FAT2026000000042".to_string()),
        doc_type: DocumentType::UblInvoice,
        document_date,
        direction,
        lifecycle_status: InvoiceLifecycleStatus::Active,
        payment_method,
        currency: currency.to_string(),
        fx_rate,
        counterparty_vkn: Some("3230512384".to_string()),
        counterparty_name: Some("Opet Petrolculuk A.S.".to_string()),
        lines: vec![NormalizedLine {
            line_no: 1,
            description: "MOTORIN AKARYAKIT".to_string(),
            quantity: dec("1"),
            unit_price: dec("100.01"),
            line_extension_amount: dec("100.01"),
            vat_rate: dec("0.20"),
            vat_amount: dec("20.00"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: true,
        }],
        total_payable: dec("120.01"),
    }
}

#[test]
fn kurus_rounding_70_30_split_balances_real_and_memo_lines_exactly() {
    // Verify split_ratio_try directly on 100.01 * 0.70 = 70.007 -> (70.01, 30.00)
    let (ded, kkeg) = split_ratio_try(dec("100.01"), dec("0.70"));
    assert_eq!(ded, dec("70.01"));
    assert_eq!(kkeg, dec("30.00"));
    assert_eq!(ded + kkeg, dec("100.01"));

    let doc = sample_doc(
        DocumentDirection::Purchase,
        NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        PaymentMethod::CompanyCard,
        "TRY",
        None,
    );
    let company = sample_company(KkegExpensePolicy::SubAccount770);
    let accounts = CounterpartyAccounts::default();

    let classified = vec![ClassifiedLine {
        line_no: 1,
        description: "MOTORIN AKARYAKIT".to_string(),
        target_account: "770.10".to_string(),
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

    let entry = build_tdhp_voucher(
        &doc,
        &classified,
        &company,
        NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        &accounts,
    )
    .expect("voucher should build and balance");

    assert_eq!(entry.approval_status, ApprovalStatus::Draft);
    assert_eq!(entry.entry_version, 1);
    verify_voucher_balance(&entry).expect("voucher must pass strict real+memo balance check");

    let real_debit: Decimal = entry
        .lines
        .iter()
        .filter(|l| !l.is_memo_account)
        .map(|l| l.debit_try)
        .sum();
    let real_credit: Decimal = entry
        .lines
        .iter()
        .filter(|l| !l.is_memo_account)
        .map(|l| l.credit_try)
        .sum();
    assert_eq!(real_debit, dec("120.01"));
    assert_eq!(real_credit, dec("120.01"));

    // 70.01 base deductible + 30.00 base KKEG + 14.00 VAT deductible + 6.00 VAT KKEG = 120.01
    // Total KKEG = 30.00 + 6.00 = 36.00 -> mirrored in 950.01 Dr / 951.01 Cr
    let memo_debit: Decimal = entry
        .lines
        .iter()
        .filter(|l| l.is_memo_account)
        .map(|l| l.debit_try)
        .sum();
    let memo_credit: Decimal = entry
        .lines
        .iter()
        .filter(|l| l.is_memo_account)
        .map(|l| l.credit_try)
        .sum();
    assert_eq!(memo_debit, dec("36.00"));
    assert_eq!(memo_credit, dec("36.00"));

    // Counterparty credit routed to CompanyCard -> 309.01
    assert!(entry
        .lines
        .iter()
        .any(|l| !l.is_memo_account && l.account_code == "309.01" && l.credit_try == dec("120.01")));
    // Deductible VAT routed to 191.20
    assert!(entry
        .lines
        .iter()
        .any(|l| !l.is_memo_account && l.account_code == "191.20" && l.debit_try == dec("14.00")));
    // Memo lines 950.01 and 951.01 present
    assert!(entry
        .lines
        .iter()
        .any(|l| l.is_memo_account && l.account_code == "950.01" && l.debit_try == dec("36.00")));
    assert!(entry
        .lines
        .iter()
        .any(|l| l.is_memo_account && l.account_code == "951.01" && l.credit_try == dec("36.00")));
}

#[test]
fn late_invoice_preserves_distinct_document_date_and_posting_date() {
    let document_date = NaiveDate::from_ymd_opt(2026, 3, 29).unwrap();
    let posting_date = NaiveDate::from_ymd_opt(2026, 4, 5).unwrap();
    let doc = sample_doc(
        DocumentDirection::Purchase,
        document_date,
        PaymentMethod::OpenAccount,
        "TRY",
        None,
    );
    let company = sample_company(KkegExpensePolicy::SubAccount770);
    let accounts = CounterpartyAccounts::default();

    let classified = vec![ClassifiedLine {
        line_no: 1,
        description: "BULUT SUNUCU KIRASI".to_string(),
        target_account: "770.20".to_string(),
        kkeg_account: None,
        expense_policy: ExpensePolicy::FullDeductible,
        line_extension_amount: dec("1000.00"),
        vat_rate: dec("0.20"),
        vat_amount: dec("200.00"),
        tevkifat_ratio: None,
        tevkifat_amount: Decimal::ZERO,
        vat2_pending_payment: false,
        emit_memo_950_951: false,
        deductible_ratio: Decimal::ONE,
        kkeg_ratio: Decimal::ZERO,
        confidence: dec("0.95"),
    }];

    let entry = build_tdhp_voucher(&doc, &classified, &company, posting_date, &accounts)
        .expect("late invoice voucher should succeed");

    assert_eq!(entry.document_date, document_date);
    assert_eq!(entry.posting_date, posting_date);
    assert_eq!(entry.document_id, doc.id);
    assert!(entry
        .lines
        .iter()
        .any(|l| !l.is_memo_account && l.account_code == "320.01" && l.credit_try == dec("1200.00")));
}

#[test]
fn tevkifat_purchase_routes_kdv2_to_pending_and_payable_accounts() {
    let date = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
    let doc = sample_doc(
        DocumentDirection::Purchase,
        date,
        PaymentMethod::OpenAccount,
        "TRY",
        None,
    );
    let company = sample_company(KkegExpensePolicy::SubAccount770);
    let accounts = CounterpartyAccounts::default();

    // Base 1000, VAT 200 (20%), 5/10 tevkifat -> 100 withheld, 100 vendor VAT, payable to vendor = 1100
    let classified = vec![ClassifiedLine {
        line_no: 1,
        description: "TEMIZLIK HIZMETI".to_string(),
        target_account: "770.30".to_string(),
        kkeg_account: None,
        expense_policy: ExpensePolicy::FullDeductible,
        line_extension_amount: dec("1000.00"),
        vat_rate: dec("0.20"),
        vat_amount: dec("200.00"),
        tevkifat_ratio: Some((5, 10)),
        tevkifat_amount: dec("100.00"),
        vat2_pending_payment: true,
        emit_memo_950_951: false,
        deductible_ratio: Decimal::ONE,
        kkeg_ratio: Decimal::ZERO,
        confidence: dec("1.00"),
    }];

    let entry = build_tdhp_voucher(&doc, &classified, &company, date, &accounts)
        .expect("tevkifat voucher should balance");

    // 191.20 Dr 100 (vendor VAT), 191.90 Dr 100 (withheld KDV-2), 360.01 Cr 100, 320.01 Cr 1100
    assert!(entry
        .lines
        .iter()
        .any(|l| l.account_code == "191.20" && l.debit_try == dec("100.00")));
    assert!(entry
        .lines
        .iter()
        .any(|l| l.account_code == "191.90" && l.debit_try == dec("100.00")));
    assert!(entry
        .lines
        .iter()
        .any(|l| l.account_code == "360.01" && l.credit_try == dec("100.00")));
    assert!(entry
        .lines
        .iter()
        .any(|l| l.account_code == "320.01" && l.credit_try == dec("1100.00")));
}

#[test]
fn fx_document_converts_to_try_and_rejects_missing_rate() {
    let date = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
    let company = sample_company(KkegExpensePolicy::SubAccount770);
    let accounts = CounterpartyAccounts::default();

    let classified = vec![ClassifiedLine {
        line_no: 1,
        description: "SAAS LICENSE".to_string(),
        target_account: "600.01".to_string(),
        kkeg_account: None,
        expense_policy: ExpensePolicy::FullDeductible,
        line_extension_amount: dec("100.00"),
        vat_rate: dec("0.20"),
        vat_amount: dec("20.00"),
        tevkifat_ratio: None,
        tevkifat_amount: Decimal::ZERO,
        vat2_pending_payment: false,
        emit_memo_950_951: false,
        deductible_ratio: Decimal::ONE,
        kkeg_ratio: Decimal::ZERO,
        confidence: dec("1.00"),
    }];

    // Missing FX rate must fail
    let doc_missing = sample_doc(
        DocumentDirection::Sale,
        date,
        PaymentMethod::OpenAccount,
        "USD",
        None,
    );
    let err = build_tdhp_voucher(&doc_missing, &classified, &company, date, &accounts)
        .expect_err("USD without fx_rate must fail");
    assert_eq!(err, LedgerError::MissingFxRate("USD".to_string()));

    // With FX rate = 38.50: 100 USD -> 3850.00 TRY, 20 USD -> 770.00 TRY, Dr 120.01 4620.00 TRY
    let doc_fx = sample_doc(
        DocumentDirection::Sale,
        date,
        PaymentMethod::OpenAccount,
        "USD",
        Some(dec("38.50")),
    );
    let entry = build_tdhp_voucher(&doc_fx, &classified, &company, date, &accounts)
        .expect("USD sale with fx_rate should succeed");

    assert!(entry.lines.iter().any(|l| l.account_code == "120.01"
        && l.debit_try == dec("4620.00")
        && l.orig_currency.as_deref() == Some("USD")
        && l.fx_rate == Some(dec("38.50"))));
    assert!(entry
        .lines
        .iter()
        .any(|l| l.account_code == "600.01" && l.credit_try == dec("3850.00")));
    assert!(entry
        .lines
        .iter()
        .any(|l| l.account_code == "391.20" && l.credit_try == dec("770.00")));
}

#[test]
fn unbalanced_memo_line_cannot_mask_unbalanced_real_line() {
    let date = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
    // Real lines: Dr 110, Cr 100 (+10 net debit imbalance)
    // Memo lines: Dr 0, Cr 10 (-10 net credit imbalance)
    // Naive total across all lines would look balanced (110 == 110),
    // but separate verification MUST reject with UnbalancedRealLines!
    let entry = JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: date,
        posting_date: date,
        entry_version: 1,
        approval_status: ApprovalStatus::Draft,
        description: "Tampered voucher".to_string(),
        lines: vec![
            JournalLine {
                account_code: "770.01".to_string(),
                description: "Expense".to_string(),
                debit_try: dec("110.00"),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "320.01".to_string(),
                description: "Vendor".to_string(),
                debit_try: Decimal::ZERO,
                credit_try: dec("100.00"),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "951.01".to_string(),
                description: "Fake memo credit".to_string(),
                debit_try: Decimal::ZERO,
                credit_try: dec("10.00"),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: true,
            },
        ],
    };

    let err = verify_voucher_balance(&entry)
        .expect_err("memo imbalance must never mask real line imbalance");
    assert_eq!(
        err,
        LedgerError::UnbalancedRealLines {
            debit: dec("110.00"),
            credit: dec("100.00"),
        }
    );
}

#[test]
fn passenger_car_kist_amortisman_october_acquisition_and_second_hand_guard() {
    let params = sample_tax_params_2026();

    // Acquired 2026-10-15, 5 years, base 2,000,000 TRY, ExpenseUpToCap (cap = 1,380,000 TRY)
    let asset = FixedAssetInput {
        acquisition_date: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        base_cost_try: dec("2000000.00"),
        otv_kdv_try: dec("1500000.00"),
        useful_life_years: 5,
        is_passenger_car: true,
        is_second_hand: false,
        is_passenger_car_cap_exempt: false,
        otv_kdv_election: OtvKdvElection::ExpenseUpToCap,
    };

    let schedule = calculate_depreciation_schedule(&asset, &params)
        .expect("kist amortisman schedule should succeed");

    assert_eq!(schedule.len(), 5);

    // Year 1 (2026): Oct, Nov, Dec = 3 months -> 2,000,000 * 0.20 * 3/12 = 100,000.00
    assert_eq!(schedule[0].year, 2026);
    assert_eq!(schedule[0].months_counted, 3);
    assert_eq!(schedule[0].total_depreciation_try, dec("100000.00"));
    assert_eq!(schedule[0].deductible_try, dec("69000.00"));
    assert_eq!(schedule[0].kkeg_try, dec("31000.00"));

    // Middle years (2027, 2028, 2029): 12 months each -> 400,000.00
    for (idx, expected_year) in [(1, 2027), (2, 2028), (3, 2029)] {
        assert_eq!(schedule[idx].year, expected_year);
        assert_eq!(schedule[idx].months_counted, 12);
        assert_eq!(schedule[idx].total_depreciation_try, dec("400000.00"));
        assert_eq!(schedule[idx].deductible_try, dec("276000.00"));
        assert_eq!(schedule[idx].kkeg_try, dec("124000.00"));
    }

    // Final year (2030): 12 + remaining 9 months = 21 months -> 700,000.00
    assert_eq!(schedule[4].year, 2030);
    assert_eq!(schedule[4].months_counted, 21);
    assert_eq!(schedule[4].total_depreciation_try, dec("700000.00"));
    assert_eq!(schedule[4].deductible_try, dec("483000.00"));
    assert_eq!(schedule[4].kkeg_try, dec("217000.00"));

    // Exact sum checks across all 5 years
    let total_sum: Decimal = schedule.iter().map(|r| r.total_depreciation_try).sum();
    let ded_sum: Decimal = schedule.iter().map(|r| r.deductible_try).sum();
    let kkeg_sum: Decimal = schedule.iter().map(|r| r.kkeg_try).sum();
    assert_eq!(total_sum, dec("2000000.00"));
    assert_eq!(ded_sum, dec("1380000.00"));
    assert_eq!(kkeg_sum, dec("620000.00"));
    assert_eq!(ded_sum + kkeg_sum, total_sum);

    // 2nd-hand passenger car with ExpenseUpToCap MUST fail
    let second_hand = FixedAssetInput {
        is_second_hand: true,
        ..asset.clone()
    };
    let err = calculate_depreciation_schedule(&second_hand, &params)
        .expect_err("second-hand car cannot expense OTV+KDV");
    assert_eq!(err, LedgerError::SecondHandCannotExpenseOtvKdv);

    // 2nd-hand passenger car with CapitalizeTo254 MUST succeed using incl_tax cap (2,600,000)
    let second_hand_cap = FixedAssetInput {
        is_second_hand: true,
        base_cost_try: dec("2500000.00"),
        otv_kdv_try: dec("500000.00"),
        otv_kdv_election: OtvKdvElection::CapitalizeTo254,
        ..asset
    };
    let cap_schedule = calculate_depreciation_schedule(&second_hand_cap, &params)
        .expect("second-hand car with CapitalizeTo254 should succeed");
    let cap_total: Decimal = cap_schedule.iter().map(|r| r.total_depreciation_try).sum();
    let cap_ded: Decimal = cap_schedule.iter().map(|r| r.deductible_try).sum();
    let cap_kkeg: Decimal = cap_schedule.iter().map(|r| r.kkeg_try).sum();
    assert_eq!(cap_total, dec("3000000.00"));
    assert_eq!(cap_ded, dec("2600000.00"));
    assert_eq!(cap_kkeg, dec("400000.00"));
}

#[test]
fn depreciation_non_divisible_life_and_cap_exempt_sum_exactly() {
    let params = sample_tax_params_2026();

    // Rent-a-car cap-exempt vehicle: 100,000 TRY over 3 years -> 33333.33 + 33333.33 + 33333.34 = 100000.00
    let exempt_car = FixedAssetInput {
        acquisition_date: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        base_cost_try: dec("100000.00"),
        otv_kdv_try: Decimal::ZERO,
        useful_life_years: 3,
        is_passenger_car: true,
        is_second_hand: false,
        is_passenger_car_cap_exempt: true,
        otv_kdv_election: OtvKdvElection::CapitalizeTo254,
    };

    let schedule = calculate_depreciation_schedule(&exempt_car, &params)
        .expect("cap-exempt schedule should succeed");
    assert_eq!(schedule.len(), 3);
    assert_eq!(schedule[0].months_counted, 12);
    assert_eq!(schedule[0].total_depreciation_try, dec("33333.33"));
    assert_eq!(schedule[1].total_depreciation_try, dec("33333.33"));
    assert_eq!(schedule[2].total_depreciation_try, dec("33333.34"));
    assert!(schedule.iter().all(|r| r.kkeg_try == Decimal::ZERO));

    // Invalid useful life = 0 fails
    let invalid = FixedAssetInput {
        useful_life_years: 0,
        ..exempt_car
    };
    assert!(matches!(
        calculate_depreciation_schedule(&invalid, &params),
        Err(LedgerError::InvalidAsset(_))
    ));
}

#[test]
fn verify_voucher_balance_rejects_empty_negative_both_sides_and_unbalanced_memo() {
    let date = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();

    let empty = JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: date,
        posting_date: date,
        entry_version: 1,
        approval_status: ApprovalStatus::Draft,
        description: "Empty".to_string(),
        lines: vec![],
    };
    assert_eq!(verify_voucher_balance(&empty), Err(LedgerError::EmptyVoucher));

    let both_sides = JournalEntry {
        lines: vec![JournalLine {
            account_code: "770.01".to_string(),
            description: "Invalid".to_string(),
            debit_try: dec("50.00"),
            credit_try: dec("50.00"),
            orig_currency: None,
            orig_amount: None,
            fx_rate: None,
            is_memo_account: false,
        }],
        ..empty.clone()
    };
    assert_eq!(
        verify_voucher_balance(&both_sides),
        Err(LedgerError::NegativeOrBothSidesLine)
    );

    let unbalanced_memo = JournalEntry {
        lines: vec![
            JournalLine {
                account_code: "770.01".to_string(),
                description: "Expense".to_string(),
                debit_try: dec("100.00"),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "100.01".to_string(),
                description: "Cash".to_string(),
                debit_try: Decimal::ZERO,
                credit_try: dec("100.00"),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "950.01".to_string(),
                description: "Unpaired memo".to_string(),
                debit_try: dec("30.00"),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: true,
            },
        ],
        ..empty
    };
    assert_eq!(
        verify_voucher_balance(&unbalanced_memo),
        Err(LedgerError::UnbalancedMemoLines {
            debit: dec("30.00"),
            credit: Decimal::ZERO,
        })
    );
}

#[test]
fn sale_return_with_vat2_pending_false_does_not_emit_191_90_or_360_01() {
    let date = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
    let doc = sample_doc(
        DocumentDirection::SaleReturn,
        date,
        PaymentMethod::OpenAccount,
        "TRY",
        None,
    );
    let company = sample_company(KkegExpensePolicy::SubAccount770);
    let accounts = CounterpartyAccounts::default();

    let classified = vec![ClassifiedLine {
        line_no: 1,
        description: "TEMIZLIK HIZMETI IADE".to_string(),
        target_account: "610.01".to_string(),
        kkeg_account: None,
        expense_policy: ExpensePolicy::FullDeductible,
        line_extension_amount: dec("1000.00"),
        vat_rate: dec("0.20"),
        vat_amount: dec("200.00"),
        tevkifat_ratio: Some((5, 10)),
        tevkifat_amount: dec("100.00"),
        vat2_pending_payment: false,
        emit_memo_950_951: false,
        deductible_ratio: Decimal::ONE,
        kkeg_ratio: Decimal::ZERO,
        confidence: dec("1.00"),
    }];

    let entry = build_tdhp_voucher(&doc, &classified, &company, date, &accounts)
        .expect("sale return voucher should build and balance");

    verify_voucher_balance(&entry).expect("sale return voucher must pass strict balance check");
    assert!(
        !entry.lines.iter().any(|l| l.account_code == "191.90"),
        "SaleReturn with vat2_pending_payment=false must not emit 191.90"
    );
    assert!(
        !entry.lines.iter().any(|l| l.account_code == "360.01"),
        "SaleReturn with vat2_pending_payment=false must not emit 360.01"
    );
    assert!(entry
        .lines
        .iter()
        .any(|l| l.account_code == "191.20" && l.debit_try == dec("100.00")));
    assert!(entry
        .lines
        .iter()
        .any(|l| l.account_code == "120.01" && l.credit_try == dec("1100.00")));
}
