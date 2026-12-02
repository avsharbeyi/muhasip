use chrono::NaiveDate;
use muhasip_ledger::fx_valuation::{
    build_fx_valuation_entry, FxPosition, FxValuationDirection, FX_GAIN_ACCOUNT, FX_LOSS_ACCOUNT,
};
use muhasip_ledger::{verify_voucher_balance, LedgerError};
use rust_decimal::Decimal;
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

#[test]
fn usd_bank_asset_fx_gain_posts_debit_102_credit_646_01() {
    // USD bank account 102.02 holds 10_000 USD booked at 340_000.00 TRY (34.00)
    // TCMB period-end rate = 35.50 -> valued = 355_000.00 TRY -> gain = +15_000.00 TRY
    // Expected: Dr 102.02 15_000.00, Cr 646.01 15_000.00
    let pos = FxPosition {
        account_code: "102.02".to_owned(),
        orig_currency: "USD".to_owned(),
        foreign_balance: dec("10000.00"),
        book_value_try: dec("340000.00"),
        is_asset_side: true,
    };
    let date = NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();

    let res = build_fx_valuation_entry(&pos, dec("35.50"), date).expect("valuation succeeds");

    assert_eq!(res.valued_try, dec("355000.00"));
    assert_eq!(res.diff_try, dec("15000.00"));
    assert_eq!(res.direction, FxValuationDirection::Gain);

    let entry = res.journal_entry.expect("balanced voucher generated");
    verify_voucher_balance(&entry).expect("voucher must be balanced");
    assert_eq!(entry.lines.len(), 2);
    assert_eq!(entry.lines[0].account_code, "102.02");
    assert_eq!(entry.lines[0].debit_try, dec("15000.00"));
    assert_eq!(entry.lines[0].credit_try, Decimal::ZERO);
    assert_eq!(entry.lines[1].account_code, FX_GAIN_ACCOUNT);
    assert_eq!(entry.lines[1].debit_try, Decimal::ZERO);
    assert_eq!(entry.lines[1].credit_try, dec("15000.00"));
}

#[test]
fn eur_supplier_liability_increase_posts_debit_656_01_credit_320() {
    // EUR supplier liability 320.05 holds 5_000 EUR booked at 180_000.00 TRY (36.00)
    // TCMB period-end rate = 38.25 -> valued = 191_250.00 TRY -> diff = +11_250.00 TRY (FX Loss!)
    // Expected: Dr 656.01 11_250.00, Cr 320.05 11_250.00
    let pos = FxPosition {
        account_code: "320.05".to_owned(),
        orig_currency: "EUR".to_owned(),
        foreign_balance: dec("5000.00"),
        book_value_try: dec("180000.00"),
        is_asset_side: false,
    };
    let date = NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();

    let res = build_fx_valuation_entry(&pos, dec("38.25"), date).expect("valuation succeeds");

    assert_eq!(res.valued_try, dec("191250.00"));
    assert_eq!(res.diff_try, dec("11250.00"));
    assert_eq!(res.direction, FxValuationDirection::Loss);

    let entry = res.journal_entry.expect("balanced voucher generated");
    verify_voucher_balance(&entry).expect("voucher must be balanced");
    assert_eq!(entry.lines.len(), 2);
    assert_eq!(entry.lines[0].account_code, FX_LOSS_ACCOUNT);
    assert_eq!(entry.lines[0].debit_try, dec("11250.00"));
    assert_eq!(entry.lines[0].credit_try, Decimal::ZERO);
    assert_eq!(entry.lines[1].account_code, "320.05");
    assert_eq!(entry.lines[1].debit_try, Decimal::ZERO);
    assert_eq!(entry.lines[1].credit_try, dec("11250.00"));
}

#[test]
fn asset_fx_loss_and_liability_fx_gain_post_opposite_sides() {
    let date = NaiveDate::from_ymd_opt(2026, 6, 30).unwrap();

    // Asset loss: 120.03 USD receivable drops from 36_000 to 35_000 -> Dr 656.01, Cr 120.03
    let asset_pos = FxPosition {
        account_code: "120.03".to_owned(),
        orig_currency: "USD".to_owned(),
        foreign_balance: dec("1000.00"),
        book_value_try: dec("36000.00"),
        is_asset_side: true,
    };
    let asset_res = build_fx_valuation_entry(&asset_pos, dec("35.00"), date).unwrap();
    assert_eq!(asset_res.direction, FxValuationDirection::Loss);
    let asset_entry = asset_res.journal_entry.unwrap();
    verify_voucher_balance(&asset_entry).unwrap();
    assert_eq!(asset_entry.lines[0].account_code, FX_LOSS_ACCOUNT);
    assert_eq!(asset_entry.lines[0].debit_try, dec("1000.00"));
    assert_eq!(asset_entry.lines[1].account_code, "120.03");
    assert_eq!(asset_entry.lines[1].credit_try, dec("1000.00"));

    // Liability gain: 300.02 EUR loan drops from 40_000 to 38_500 -> Dr 300.02, Cr 646.01
    let liab_pos = FxPosition {
        account_code: "300.02".to_owned(),
        orig_currency: "EUR".to_owned(),
        foreign_balance: dec("1000.00"),
        book_value_try: dec("40000.00"),
        is_asset_side: false,
    };
    let liab_res = build_fx_valuation_entry(&liab_pos, dec("38.50"), date).unwrap();
    assert_eq!(liab_res.direction, FxValuationDirection::Gain);
    let liab_entry = liab_res.journal_entry.unwrap();
    verify_voucher_balance(&liab_entry).unwrap();
    assert_eq!(liab_entry.lines[0].account_code, "300.02");
    assert_eq!(liab_entry.lines[0].debit_try, dec("1500.00"));
    assert_eq!(liab_entry.lines[1].account_code, FX_GAIN_ACCOUNT);
    assert_eq!(liab_entry.lines[1].credit_try, dec("1500.00"));
}

#[test]
fn zero_fx_diff_produces_no_voucher_and_non_positive_rate_errors() {
    let date = NaiveDate::from_ymd_opt(2026, 9, 30).unwrap();
    let pos = FxPosition {
        account_code: "102.02".to_owned(),
        orig_currency: "USD".to_owned(),
        foreign_balance: dec("1000.00"),
        book_value_try: dec("35000.00"),
        is_asset_side: true,
    };

    let zero_res = build_fx_valuation_entry(&pos, dec("35.00"), date).unwrap();
    assert_eq!(zero_res.diff_try, Decimal::ZERO);
    assert_eq!(zero_res.direction, FxValuationDirection::Zero);
    assert!(zero_res.journal_entry.is_none());

    let err = build_fx_valuation_entry(&pos, Decimal::ZERO, date).unwrap_err();
    assert_eq!(err, LedgerError::MissingFxRate("USD".to_owned()));
}
