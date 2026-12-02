use chrono::NaiveDate;
use muhasip_tax_params::{TaxParamError, TaxParamRegistry, TaxParameters};
use rust_decimal::Decimal;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(prefix: &str) -> Self {
        let id = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "muhasip_tax_params_{}_{}_{}",
            prefix,
            std::process::id(),
            id
        ));
        fs::create_dir_all(&path).expect("create temp test dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal in test")
}

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date in test")
}

#[test]
fn loads_real_tax_data_dir_and_resolves_2025_and_2026() {
    let tax_data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tax-data");
    let registry =
        TaxParamRegistry::load_from_dir(&tax_data_dir).expect("load workspace tax-data dir");

    let params_2025 = registry
        .resolve_for_date(date(2025, 5, 15))
        .expect("resolve 2025-05-15");
    assert_eq!(params_2025.effective_from, date(2025, 1, 1));
    assert_eq!(
        params_2025.vat_rates,
        vec![dec("0.01"), dec("0.10"), dec("0.20")]
    );
    assert_eq!(params_2025.passenger_car_deductible_ratio, dec("0.70"));
    assert_eq!(params_2025.passenger_car_kkeg_ratio, dec("0.30"));
    assert_eq!(params_2025.passenger_car_monthly_rent_cap_try, dec("37000"));
    assert_eq!(
        params_2025.passenger_car_otv_kdv_expense_cap_try,
        dec("990000")
    );
    assert_eq!(
        params_2025.passenger_car_depr_cap_excl_tax_try,
        dec("1100000")
    );
    assert_eq!(
        params_2025.passenger_car_depr_cap_incl_tax_try,
        dec("2100000")
    );
    assert_eq!(params_2025.fixed_asset_direct_expense_limit_try, dec("9900"));
    assert_eq!(params_2025.rent_withholding_rate, dec("0.20"));
    assert_eq!(params_2025.smm_withholding_rate, dec("0.20"));

    let params_2026 = registry
        .resolve_for_date(date(2026, 3, 20))
        .expect("resolve 2026-03-20");
    assert_eq!(params_2026.effective_from, date(2026, 1, 1));
    assert_eq!(params_2026.passenger_car_monthly_rent_cap_try, dec("49000"));
    assert_eq!(
        params_2026.passenger_car_otv_kdv_expense_cap_try,
        dec("1200000")
    );
    assert_eq!(
        params_2026.passenger_car_depr_cap_excl_tax_try,
        dec("1380000")
    );
    assert_eq!(
        params_2026.passenger_car_depr_cap_incl_tax_try,
        dec("2600000")
    );
    assert_eq!(
        params_2026.fixed_asset_direct_expense_limit_try,
        dec("12000")
    );
}

#[test]
fn resolves_mid_year_tax_parameter_change() {
    let dir = TempDirGuard::new("mid_year");

    let jan_toml = r#"
effective_from = "2025-01-01"
vat_rates = ["0.01", "0.10", "0.20"]
passenger_car_deductible_ratio = "0.70"
passenger_car_kkeg_ratio = "0.30"
passenger_car_monthly_rent_cap_try = "37000"
passenger_car_otv_kdv_expense_cap_try = "990000"
passenger_car_depr_cap_excl_tax_try = "1100000"
passenger_car_depr_cap_incl_tax_try = "2100000"
fixed_asset_direct_expense_limit_try = "9900"
rent_withholding_rate = "0.20"
smm_withholding_rate = "0.20"
"#;

    let jul_toml = r#"
effective_from = "2025-07-10"
vat_rates = ["0.01", "0.10", "0.22"]
passenger_car_deductible_ratio = "0.70"
passenger_car_kkeg_ratio = "0.30"
passenger_car_monthly_rent_cap_try = "42000"
passenger_car_otv_kdv_expense_cap_try = "1050000"
passenger_car_depr_cap_excl_tax_try = "1200000"
passenger_car_depr_cap_incl_tax_try = "2300000"
fixed_asset_direct_expense_limit_try = "10500"
rent_withholding_rate = "0.20"
smm_withholding_rate = "0.20"
"#;

    fs::write(dir.path().join("effective_2025_01_01.toml"), jan_toml).unwrap();
    fs::write(dir.path().join("effective_2025_07_10.toml"), jul_toml).unwrap();

    let registry = TaxParamRegistry::load_from_dir(dir.path()).expect("load mid-year snapshots");

    let before = registry
        .resolve_for_date(date(2025, 7, 9))
        .expect("resolve 2025-07-09");
    assert_eq!(before.effective_from, date(2025, 1, 1));
    assert_eq!(before.passenger_car_monthly_rent_cap_try, dec("37000"));
    assert_eq!(before.vat_rates, vec![dec("0.01"), dec("0.10"), dec("0.20")]);

    let on_effective = registry
        .resolve_for_date(date(2025, 7, 10))
        .expect("resolve 2025-07-10");
    assert_eq!(on_effective.effective_from, date(2025, 7, 10));
    assert_eq!(
        on_effective.passenger_car_monthly_rent_cap_try,
        dec("42000")
    );
    assert_eq!(
        on_effective.vat_rates,
        vec![dec("0.01"), dec("0.10"), dec("0.22")]
    );
}

#[test]
fn returns_error_for_date_before_earliest_snapshot() {
    let snapshot = TaxParameters {
        effective_from: date(2025, 1, 1),
        vat_rates: vec![dec("0.01"), dec("0.10"), dec("0.20")],
        passenger_car_deductible_ratio: dec("0.70"),
        passenger_car_kkeg_ratio: dec("0.30"),
        passenger_car_monthly_rent_cap_try: dec("37000"),
        passenger_car_otv_kdv_expense_cap_try: dec("990000"),
        passenger_car_depr_cap_excl_tax_try: dec("1100000"),
        passenger_car_depr_cap_incl_tax_try: dec("2100000"),
        fixed_asset_direct_expense_limit_try: dec("9900"),
        rent_withholding_rate: dec("0.20"),
        smm_withholding_rate: dec("0.20"),
    };

    let registry = TaxParamRegistry::from_snapshots(vec![snapshot]).expect("valid snapshot");
    let err = registry
        .resolve_for_date(date(2020, 1, 1))
        .expect_err("2020-01-01 should fail");
    assert!(matches!(err, TaxParamError::NoSnapshotForDate(d) if d == date(2020, 1, 1)));
}

#[test]
fn rejects_invalid_passenger_car_ratios() {
    let invalid = TaxParameters {
        effective_from: date(2025, 1, 1),
        vat_rates: vec![dec("0.01"), dec("0.10"), dec("0.20")],
        passenger_car_deductible_ratio: dec("0.70"),
        passenger_car_kkeg_ratio: dec("0.25"),
        passenger_car_monthly_rent_cap_try: dec("37000"),
        passenger_car_otv_kdv_expense_cap_try: dec("990000"),
        passenger_car_depr_cap_excl_tax_try: dec("1100000"),
        passenger_car_depr_cap_incl_tax_try: dec("2100000"),
        fixed_asset_direct_expense_limit_try: dec("9900"),
        rent_withholding_rate: dec("0.20"),
        smm_withholding_rate: dec("0.20"),
    };

    let err = TaxParamRegistry::from_snapshots(vec![invalid])
        .expect_err("ratio sum != 1.00 must be rejected");
    assert!(matches!(err, TaxParamError::InvalidParameter(_)));
}

fn sample_snapshot(effective_from: NaiveDate) -> TaxParameters {
    TaxParameters {
        effective_from,
        vat_rates: vec![dec("0.01"), dec("0.10"), dec("0.20")],
        passenger_car_deductible_ratio: dec("0.70"),
        passenger_car_kkeg_ratio: dec("0.30"),
        passenger_car_monthly_rent_cap_try: dec("37000"),
        passenger_car_otv_kdv_expense_cap_try: dec("990000"),
        passenger_car_depr_cap_excl_tax_try: dec("1100000"),
        passenger_car_depr_cap_incl_tax_try: dec("2100000"),
        fixed_asset_direct_expense_limit_try: dec("9900"),
        rent_withholding_rate: dec("0.20"),
        smm_withholding_rate: dec("0.20"),
    }
}

#[test]
fn rejects_empty_registry_from_vec_and_empty_dir() {
    let err = TaxParamRegistry::from_snapshots(vec![]).expect_err("empty vec must fail");
    assert!(matches!(err, TaxParamError::EmptyRegistry));

    let empty_dir = TempDirGuard::new("empty");
    let err = TaxParamRegistry::load_from_dir(empty_dir.path()).expect_err("empty dir must fail");
    assert!(matches!(err, TaxParamError::EmptyRegistry));
}

#[test]
fn rejects_duplicate_effective_from_dates() {
    let s1 = sample_snapshot(date(2025, 1, 1));
    let s2 = sample_snapshot(date(2025, 1, 1));
    let err = TaxParamRegistry::from_snapshots(vec![s1, s2])
        .expect_err("duplicate effective_from must be rejected");
    assert!(matches!(err, TaxParamError::InvalidParameter(_)));
}

#[test]
fn ignores_non_toml_files_in_directory() {
    let dir = TempDirGuard::new("non_toml");
    fs::write(dir.path().join("README.md"), "# not a toml snapshot").unwrap();
    fs::write(
        dir.path().join("effective_2025_01_01.toml"),
        r#"
effective_from = "2025-01-01"
vat_rates = ["0.01", "0.10", "0.20"]
passenger_car_deductible_ratio = "0.70"
passenger_car_kkeg_ratio = "0.30"
passenger_car_monthly_rent_cap_try = "37000"
passenger_car_otv_kdv_expense_cap_try = "990000"
passenger_car_depr_cap_excl_tax_try = "1100000"
passenger_car_depr_cap_incl_tax_try = "2100000"
fixed_asset_direct_expense_limit_try = "9900"
rent_withholding_rate = "0.20"
smm_withholding_rate = "0.20"
"#,
    )
    .unwrap();

    let registry = TaxParamRegistry::load_from_dir(dir.path()).expect("ignore non-toml files");
    let resolved = registry
        .resolve_for_date(date(2025, 1, 1))
        .expect("exact effective_from boundary resolves");
    assert_eq!(resolved.effective_from, date(2025, 1, 1));
}

#[test]
fn rejects_invalid_vat_rates_and_caps() {
    let mut empty_vat = sample_snapshot(date(2025, 1, 1));
    empty_vat.vat_rates = vec![];
    assert!(matches!(
        TaxParamRegistry::from_snapshots(vec![empty_vat]),
        Err(TaxParamError::InvalidParameter(_))
    ));

    let mut bad_vat = sample_snapshot(date(2025, 1, 1));
    bad_vat.vat_rates = vec![dec("1.50")];
    assert!(matches!(
        TaxParamRegistry::from_snapshots(vec![bad_vat]),
        Err(TaxParamError::InvalidParameter(_))
    ));

    let mut neg_cap = sample_snapshot(date(2025, 1, 1));
    neg_cap.passenger_car_monthly_rent_cap_try = dec("-1");
    assert!(matches!(
        TaxParamRegistry::from_snapshots(vec![neg_cap]),
        Err(TaxParamError::InvalidParameter(_))
    ));

    let mut inverted_depr = sample_snapshot(date(2025, 1, 1));
    inverted_depr.passenger_car_depr_cap_excl_tax_try = dec("2500000");
    inverted_depr.passenger_car_depr_cap_incl_tax_try = dec("2100000");
    assert!(matches!(
        TaxParamRegistry::from_snapshots(vec![inverted_depr]),
        Err(TaxParamError::InvalidParameter(_))
    ));
}
