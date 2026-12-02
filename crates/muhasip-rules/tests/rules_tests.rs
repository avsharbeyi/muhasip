use chrono::NaiveDate;
use muhasip_domain::{
    BookType, CompanyProfile, DocumentDirection, DocumentType, EntityType, FleetType,
    InvoiceLifecycleStatus, KkegExpensePolicy, NormalizedDocument, NormalizedLine, PaymentMethod,
    Vkn,
};
use muhasip_rules::{
    ClassificationMemoryRule, ExpensePolicy, MemoryMatchScope, MemoryStore, NaceRuleSet,
    RuleEngine, RuleError, RuleOutcome,
};
use muhasip_tax_params::TaxParameters;
use rust_decimal::Decimal;
use std::path::Path;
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

fn load_workspace_nace_rules() -> NaceRuleSet {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tax-data/nace_rules.toml");
    NaceRuleSet::load_from_file(&path).expect("load workspace tax-data/nace_rules.toml")
}

fn make_company(
    primary_nace: &str,
    fleet_type: FleetType,
    is_passenger_car_cap_exempt: bool,
    kkeg_policy: KkegExpensePolicy,
) -> CompanyProfile {
    CompanyProfile {
        vkn: Some(Vkn::parse("1234567890").unwrap()),
        tckn: None,
        sgk_workplace_nos: vec![],
        primary_nace: primary_nace.to_string(),
        secondary_naces: vec![],
        book_type: BookType::Bilanco,
        entity_type: EntityType::Ltd,
        is_edefter_subject: true,
        fleet_type,
        is_passenger_car_cap_exempt,
        kkeg_policy,
    }
}

fn make_purchase_doc(counterparty_vkn: Option<&str>, lines: Vec<NormalizedLine>) -> NormalizedDocument {
    let total_payable = lines
        .iter()
        .map(|l| l.line_extension_amount + l.vat_amount - l.tevkifat_amount)
        .sum();
    NormalizedDocument {
        id: Uuid::new_v4(),
        ettn: Some("ETTN-TEST-001".to_string()),
        doc_no: Some("FAT2026000000001".to_string()),
        doc_type: DocumentType::UblInvoice,
        document_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        direction: DocumentDirection::Purchase,
        lifecycle_status: InvoiceLifecycleStatus::Active,
        payment_method: PaymentMethod::OpenAccount,
        currency: "TRY".to_string(),
        fx_rate: None,
        counterparty_vkn: counterparty_vkn.map(ToString::to_string),
        counterparty_name: Some("Test Tedarikci A.S.".to_string()),
        lines,
        total_payable,
    }
}

#[test]
fn software_nace_passenger_car_fuel_gets_70_30_split_and_memo_950_951() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "62.01",
        FleetType::PassengerOnly,
        false,
        KkegExpensePolicy::SubAccount770,
    );
    let params = sample_tax_params_2026();
    let memory = MemoryStore::new(vec![]);

    let doc = make_purchase_doc(
        Some("3230512384"),
        vec![NormalizedLine {
            line_no: 1,
            description: "MOTORİN 50 LT AKARYAKIT".to_string(),
            quantity: dec("50"),
            unit_price: dec("40"),
            line_extension_amount: dec("2000"),
            vat_rate: dec("0.20"),
            vat_amount: dec("400"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: true,
        }],
    );

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    assert_eq!(lines.len(), 1);
    let line = &lines[0];
    assert_eq!(line.target_account, "770");
    assert_eq!(line.expense_policy, ExpensePolicy::PassengerCar7030);
    assert_eq!(line.deductible_ratio, dec("0.70"));
    assert_eq!(line.kkeg_ratio, dec("0.30"));
    assert!(line.emit_memo_950_951);
    assert_eq!(line.kkeg_account.as_deref(), Some("770.99"));
    assert!(!line.vat2_pending_payment);
}

#[test]
fn rent_a_car_exempt_company_gets_full_deductible_and_no_memo_950_951() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "77.11",
        FleetType::PassengerOnly,
        true,
        KkegExpensePolicy::SubAccount689,
    );
    let params = sample_tax_params_2026();
    let memory = MemoryStore::new(vec![]);

    let doc = make_purchase_doc(
        Some("3230512384"),
        vec![NormalizedLine {
            line_no: 1,
            description: "Benzin 95 Oktan".to_string(),
            quantity: dec("40"),
            unit_price: dec("45"),
            line_extension_amount: dec("1800"),
            vat_rate: dec("0.20"),
            vat_amount: dec("360"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: true,
        }],
    );

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    assert_eq!(lines.len(), 1);
    let line = &lines[0];
    assert_eq!(line.expense_policy, ExpensePolicy::FullDeductible);
    assert_eq!(line.deductible_ratio, Decimal::ONE);
    assert_eq!(line.kkeg_ratio, Decimal::ZERO);
    assert!(!line.emit_memo_950_951);
    assert_eq!(line.kkeg_account, None);
}

#[test]
fn tevkifat_purchase_flags_vat2_pending_payment_per_law_7491() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "62.01",
        FleetType::None,
        false,
        KkegExpensePolicy::SubAccount770,
    );
    let params = sample_tax_params_2026();
    let memory = MemoryStore::new(vec![]);

    let doc = make_purchase_doc(
        Some("9876543210"),
        vec![NormalizedLine {
            line_no: 1,
            description: "Yönetim Danışmanlık Hizmeti".to_string(),
            quantity: dec("1"),
            unit_price: dec("10000"),
            line_extension_amount: dec("10000"),
            vat_rate: dec("0.20"),
            vat_amount: dec("2000"),
            tevkifat_ratio: Some((9, 10)),
            tevkifat_amount: dec("1800"),
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: false,
        }],
    );

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    assert_eq!(lines.len(), 1);
    let line = &lines[0];
    assert!(line.vat2_pending_payment);
    assert_eq!(line.tevkifat_ratio, Some((9, 10)));
    assert_eq!(line.tevkifat_amount, dec("1800"));
}

#[test]
fn mega_vendor_rejects_vkn_only_memory_registration() {
    let shell_vkn = "6490039946".to_string();
    let mut memory = MemoryStore::new(vec![shell_vkn.clone()]);

    let err = memory
        .register_rule(ClassificationMemoryRule {
            direction: DocumentDirection::Purchase,
            counterparty_vkn: shell_vkn.clone(),
            match_scope: MemoryMatchScope::VknOnly,
            item_pattern: None,
            target_account: "770".to_string(),
            expense_policy: ExpensePolicy::PassengerCar7030,
        })
        .expect_err("mega-vendor VknOnly registration must fail");

    assert!(matches!(
        err,
        RuleError::MegaVendorRequiresItemPattern(ref vkn) if vkn == &shell_vkn
    ));

    // Registering with VknAndItem + item_pattern succeeds.
    memory
        .register_rule(ClassificationMemoryRule {
            direction: DocumentDirection::Purchase,
            counterparty_vkn: shell_vkn.clone(),
            match_scope: MemoryMatchScope::VknAndItem,
            item_pattern: Some("market".to_string()),
            target_account: "770.05".to_string(),
            expense_policy: ExpensePolicy::FullDeductible,
        })
        .expect("mega-vendor VknAndItem with pattern should succeed");

    let found = memory.lookup(DocumentDirection::Purchase, &shell_vkn, "İstasyon Market Su");
    assert!(found.is_some());
    assert_eq!(found.unwrap().target_account, "770.05");
}

#[test]
fn unrecognized_item_returns_needs_ai_classification() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "62.01",
        FleetType::None,
        false,
        KkegExpensePolicy::SubAccount770,
    );
    let params = sample_tax_params_2026();
    let memory = MemoryStore::new(vec![]);

    let doc = make_purchase_doc(
        Some("1112223334"),
        vec![NormalizedLine {
            line_no: 1,
            description: "Kuvars Rezonatör Kalibrasyon Aparatı".to_string(),
            quantity: dec("1"),
            unit_price: dec("3500"),
            line_extension_amount: dec("3500"),
            vat_rate: dec("0.20"),
            vat_amount: dec("700"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: false,
        }],
    );

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::NeedsAiClassification(prompt) = outcome else {
        panic!("expected NeedsAiClassification, got {outcome:?}");
    };

    assert_eq!(prompt.document_id, doc.id);
    assert_eq!(prompt.company_nace, "62.01");
    assert_eq!(prompt.direction, DocumentDirection::Purchase);
    assert_eq!(
        prompt.unmatched_lines,
        vec![(
            1,
            "Kuvars Rezonatör Kalibrasyon Aparatı".to_string(),
            dec("3500")
        )]
    );
}

#[test]
fn memory_rule_takes_priority_over_nace_matrix_and_respects_689_kkeg_policy() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "62.01",
        FleetType::PassengerOnly,
        false,
        KkegExpensePolicy::SubAccount689,
    );
    let params = sample_tax_params_2026();
    let mut memory = MemoryStore::new(vec![]);
    memory
        .register_rule(ClassificationMemoryRule {
            direction: DocumentDirection::Purchase,
            counterparty_vkn: "5556667778".to_string(),
            match_scope: MemoryMatchScope::VknOnly,
            item_pattern: None,
            target_account: "770.12".to_string(),
            expense_policy: ExpensePolicy::FullDeductible,
        })
        .expect("non-mega-vendor VknOnly should succeed");

    let doc = make_purchase_doc(
        Some("5556667778"),
        vec![NormalizedLine {
            line_no: 1,
            description: "Özel Yazılım Lisans Yenileme".to_string(),
            quantity: dec("1"),
            unit_price: dec("5000"),
            line_extension_amount: dec("5000"),
            vat_rate: dec("0.20"),
            vat_amount: dec("1000"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: true,
        }],
    );

    // Memory matches target_account = "770.12", and because line.is_passenger_car_related && FleetType::PassengerOnly,
    // mandatory tax policy enforces 70/30 + KKEG account 689.01!
    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    assert_eq!(lines[0].target_account, "770.12");
    assert_eq!(lines[0].expense_policy, ExpensePolicy::PassengerCar7030);
    assert_eq!(lines[0].deductible_ratio, dec("0.70"));
    assert_eq!(lines[0].kkeg_ratio, dec("0.30"));
    assert!(lines[0].emit_memo_950_951);
    assert_eq!(lines[0].kkeg_account.as_deref(), Some("689.01"));
}

#[test]
fn transport_nace_fuel_is_full_deductible_740() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "49.41",
        FleetType::CommercialOnly,
        false,
        KkegExpensePolicy::SubAccount770,
    );
    let params = sample_tax_params_2026();
    let memory = MemoryStore::new(vec![]);

    let doc = make_purchase_doc(
        Some("3230512384"),
        vec![NormalizedLine {
            line_no: 1,
            description: "Motorin 200 LT".to_string(),
            quantity: dec("200"),
            unit_price: dec("40"),
            line_extension_amount: dec("8000"),
            vat_rate: dec("0.20"),
            vat_amount: dec("1600"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: false,
        }],
    );

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    assert_eq!(lines[0].target_account, "740");
    assert_eq!(lines[0].expense_policy, ExpensePolicy::FullDeductible);
    assert_eq!(lines[0].deductible_ratio, Decimal::ONE);
    assert_eq!(lines[0].kkeg_ratio, Decimal::ZERO);
    assert!(!lines[0].emit_memo_950_951);
    assert_eq!(lines[0].kkeg_account, None);
}

#[test]
fn passenger_car_rent_cap_uses_tax_parameters_cap_and_splits_excess_to_kkeg() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "62.01",
        FleetType::PassengerOnly,
        false,
        KkegExpensePolicy::SubAccount770,
    );
    let params = sample_tax_params_2026(); // monthly rent cap = 49,000 TRY
    let memory = MemoryStore::new(vec![]);

    let doc = make_purchase_doc(
        Some("4445556667"),
        vec![NormalizedLine {
            line_no: 1,
            description: "Binek Araç Kiralama - Mart 2026".to_string(),
            quantity: dec("1"),
            unit_price: dec("98000"),
            line_extension_amount: dec("98000"),
            vat_rate: dec("0.20"),
            vat_amount: dec("19600"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: true,
        }],
    );

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    assert_eq!(lines[0].expense_policy, ExpensePolicy::PassengerCarRentCap);
    assert_eq!(lines[0].deductible_ratio, dec("0.5"));
    assert_eq!(lines[0].kkeg_ratio, dec("0.5"));
    assert!(lines[0].emit_memo_950_951);
    assert_eq!(lines[0].kkeg_account.as_deref(), Some("770.99"));
}

#[test]
fn tevkifat_on_sale_does_not_flag_vat2_pending_payment() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "62.01",
        FleetType::None,
        false,
        KkegExpensePolicy::SubAccount770,
    );
    let params = sample_tax_params_2026();
    let memory = MemoryStore::new(vec![]);

    let mut doc = make_purchase_doc(
        Some("9876543210"),
        vec![NormalizedLine {
            line_no: 1,
            description: "Yazılım Geliştirme Hizmeti".to_string(),
            quantity: dec("1"),
            unit_price: dec("20000"),
            line_extension_amount: dec("20000"),
            vat_rate: dec("0.20"),
            vat_amount: dec("4000"),
            tevkifat_ratio: Some((5, 10)),
            tevkifat_amount: dec("2000"),
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: false,
        }],
    );
    doc.direction = DocumentDirection::Sale;

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    assert_eq!(lines[0].target_account, "600");
    assert!(!lines[0].vat2_pending_payment);
}

#[test]
fn passenger_car_rent_cap_60000_vs_49000_preserves_full_decimal_precision() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    let company = make_company(
        "62.01",
        FleetType::PassengerOnly,
        false,
        KkegExpensePolicy::SubAccount770,
    );
    let params = sample_tax_params_2026(); // monthly rent cap = 49,000 TRY
    let memory = MemoryStore::new(vec![]);

    let doc = make_purchase_doc(
        Some("4445556667"),
        vec![NormalizedLine {
            line_no: 1,
            description: "Binek Araç Kiralama - Nisan 2026".to_string(),
            quantity: dec("1"),
            unit_price: dec("60000"),
            line_extension_amount: dec("60000"),
            vat_rate: dec("0.20"),
            vat_amount: dec("12000"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: true,
        }],
    );

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    let line = &lines[0];
    assert_eq!(line.expense_policy, ExpensePolicy::PassengerCarRentCap);
    let deductible_try = (dec("60000") * line.deductible_ratio).round_dp(2);
    let kkeg_try = dec("60000") - deductible_try;
    assert_eq!(deductible_try, dec("49000.00"));
    assert_eq!(kkeg_try, dec("11000.00"));
    assert!(line.emit_memo_950_951);
}

#[test]
fn commercial_only_fleet_non_passenger_fuel_overrides_70_30_to_full_deductible() {
    let engine = RuleEngine::new(load_workspace_nace_rules());
    // Software NACE 62.01 defaults fuel to PassengerCar7030, but CommercialOnly fleet
    // with is_passenger_car_related = false must override to FullDeductible.
    let company = make_company(
        "62.01",
        FleetType::CommercialOnly,
        false,
        KkegExpensePolicy::SubAccount770,
    );
    let params = sample_tax_params_2026();
    let memory = MemoryStore::new(vec![]);

    let doc = make_purchase_doc(
        Some("3230512384"),
        vec![NormalizedLine {
            line_no: 1,
            description: "MOTORİN 100 LT AKARYAKIT".to_string(),
            quantity: dec("100"),
            unit_price: dec("40"),
            line_extension_amount: dec("4000"),
            vat_rate: dec("0.20"),
            vat_amount: dec("800"),
            tevkifat_ratio: None,
            tevkifat_amount: Decimal::ZERO,
            otv_amount: Decimal::ZERO,
            is_passenger_car_related: false,
        }],
    );

    let outcome = engine.classify(&doc, &company, &params, &memory);
    let RuleOutcome::Resolved(lines) = outcome else {
        panic!("expected Resolved outcome, got {outcome:?}");
    };

    let line = &lines[0];
    assert_eq!(line.expense_policy, ExpensePolicy::FullDeductible);
    assert_eq!(line.deductible_ratio, Decimal::ONE);
    assert_eq!(line.kkeg_ratio, Decimal::ZERO);
    assert!(!line.emit_memo_950_951);
    assert_eq!(line.kkeg_account, None);
}

