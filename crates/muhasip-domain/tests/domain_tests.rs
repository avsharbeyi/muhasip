use chrono::NaiveDate;
use muhasip_domain::{
    AccountSource, BookType, CompanyAccount, CompanyProfile, DocumentDirection, DocumentType,
    DomainError, EntityType, FleetType, InvoiceLifecycleStatus, KkegExpensePolicy,
    NormalizedDocument, NormalizedLine, PaymentMethod, Tckn, Vkn,
};
use rust_decimal::Decimal;
use std::str::FromStr;
use uuid::Uuid;

#[test]
fn vkn_valid_checksums_pass() {
    let vkn1 = Vkn::parse("4810058590").expect("4810058590 should be a valid VKN");
    assert_eq!(vkn1.as_str(), "4810058590");

    let vkn2 = Vkn::parse("4810058581").expect("4810058581 should be a valid VKN");
    assert_eq!(vkn2.as_str(), "4810058581");

    let vkn3 = Vkn::parse("1234567890").expect("1234567890 should be a valid VKN");
    assert_eq!(vkn3.as_str(), "1234567890");
}

#[test]
fn vkn_invalid_checksum_length_or_chars_fail() {
    assert!(matches!(Vkn::parse("4810058591"), Err(DomainError::InvalidVkn(_))));
    assert!(matches!(Vkn::parse("4810058582"), Err(DomainError::InvalidVkn(_))));
    assert!(matches!(Vkn::parse("123456789"), Err(DomainError::InvalidVkn(_))));
    assert!(matches!(Vkn::parse("12345678901"), Err(DomainError::InvalidVkn(_))));
    assert!(matches!(Vkn::parse("481005859a"), Err(DomainError::InvalidVkn(_))));
    assert!(matches!(Vkn::parse(""), Err(DomainError::InvalidVkn(_))));
}

#[test]
fn tckn_valid_checksums_pass() {
    let tckn1 = Tckn::parse("10000000146").expect("10000000146 should be a valid TCKN");
    assert_eq!(tckn1.as_str(), "10000000146");

    // Exercises negative (7 * odd_sum - even_sum) Euclidean modulo wrap-around:
    // odd_sum = 1, even_sum = 36 => (7 - 36).rem_euclid(10) = 1; sum(first 10) = 38 => 8.
    let tckn2 = Tckn::parse("19090909018").expect("19090909018 should be a valid TCKN");
    assert_eq!(tckn2.as_str(), "19090909018");
}

#[test]
fn tckn_invalid_leading_zero_checksum_or_length_fail() {
    assert!(matches!(Tckn::parse("01234567890"), Err(DomainError::InvalidTckn(_))));
    assert!(matches!(Tckn::parse("10000000147"), Err(DomainError::InvalidTckn(_))));
    assert!(matches!(Tckn::parse("10000000157"), Err(DomainError::InvalidTckn(_))));
    assert!(matches!(Tckn::parse("1000000014"), Err(DomainError::InvalidTckn(_))));
    assert!(matches!(Tckn::parse("100000001460"), Err(DomainError::InvalidTckn(_))));
    assert!(matches!(Tckn::parse("1000000014a"), Err(DomainError::InvalidTckn(_))));
}

#[test]
fn company_profile_matches_both_vkn_and_tckn_for_sahis_sirketi() {
    let profile = CompanyProfile {
        vkn: Some(Vkn::parse("4810058590").unwrap()),
        tckn: Some(Tckn::parse("10000000146").unwrap()),
        sgk_workplace_nos: vec!["2-4120-01-01-1234567-034-01-00".to_string()],
        primary_nace: "62.01.01".to_string(),
        secondary_naces: vec!["70.22.02".to_string()],
        book_type: BookType::Bilanco,
        entity_type: EntityType::Sahis,
        is_edefter_subject: true,
        fleet_type: FleetType::Mixed,
        is_passenger_car_cap_exempt: false,
        kkeg_policy: KkegExpensePolicy::SubAccount770,
    };

    assert!(profile.matches_tax_id("4810058590"));
    assert!(profile.matches_tax_id("10000000146"));
    assert!(!profile.matches_tax_id("4810058581"));
    assert!(!profile.matches_tax_id("19090909018"));
}

#[test]
fn normalized_document_and_company_account_use_decimal_fields() {
    let line = NormalizedLine {
        line_no: 1,
        description: "Yazilim Danismanlik Hizmeti".to_string(),
        quantity: Decimal::from_str("2.50").unwrap(),
        unit_price: Decimal::from_str("1000.00").unwrap(),
        line_extension_amount: Decimal::from_str("2500.00").unwrap(),
        vat_rate: Decimal::from_str("0.20").unwrap(),
        vat_amount: Decimal::from_str("500.00").unwrap(),
        tevkifat_ratio: Some((5, 10)),
        tevkifat_amount: Decimal::from_str("250.00").unwrap(),
        otv_amount: Decimal::ZERO,
        is_passenger_car_related: false,
    };

    let doc = NormalizedDocument {
        id: Uuid::new_v4(),
        ettn: Some("11111111-2222-3333-4444-555555555555".to_string()),
        doc_no: Some("ABC2026000000001".to_string()),
        doc_type: DocumentType::UblInvoice,
        document_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        direction: DocumentDirection::Purchase,
        lifecycle_status: InvoiceLifecycleStatus::Active,
        payment_method: PaymentMethod::OpenAccount,
        currency: "TRY".to_string(),
        fx_rate: None,
        counterparty_vkn: Some("4810058581".to_string()),
        counterparty_name: Some("Ornek Teknoloji A.S.".to_string()),
        lines: vec![line],
        total_payable: Decimal::from_str("2750.00").unwrap(),
    };

    assert_eq!(doc.lines.len(), 1);
    assert_eq!(doc.total_payable, Decimal::from_str("2750.00").unwrap());
    assert_eq!(doc.doc_type, DocumentType::UblInvoice);

    let account = CompanyAccount {
        root_code: "320".to_string(),
        account_code: "320.01.001".to_string(),
        name: "Ornek Teknoloji A.S.".to_string(),
        counterparty_vkn: Some("4810058581".to_string()),
        source: AccountSource::LucaImport,
    };

    assert_eq!(account.root_code, "320");
    assert_eq!(account.source, AccountSource::LucaImport);
}
