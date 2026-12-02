use muhasip_rules::corporate_tax::{
    calculate_corporate_tax, calculate_fgk, CorporateTaxInput, FgkInput,
};
use rust_decimal::Decimal;
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

#[test]
fn fgk_calculates_10_percent_kkeg_on_excess_foreign_liabilities_with_full_precision_ratio() {
    // Foreign liabilities = 3_000_000, Equity = 1_000_000 -> Excess = 2_000_000
    // Excess ratio = 2_000_000 / 3_000_000 = 0.6666666666666666666666666667 (full precision!)
    // Financing expenses = 1_000_000
    // Restricted base = round2(1_000_000 * (2/3)) = 666_666.67 (NOT 666_700.00 or 670_000.00!)
    // FGK 10% KKEG = round2(666_666.67 * 0.10) = 66_666.67
    // Deductible financing expenses = 1_000_000.00 - 66_666.67 = 933_333.33
    let input = FgkInput {
        equity_try: dec("1000000.00"),
        foreign_liabilities_try: dec("3000000.00"),
        total_financing_expenses_try: dec("1000000.00"),
    };

    let result = calculate_fgk(&input);

    assert_eq!(result.excess_liabilities_try, dec("2000000.00"));
    assert_eq!(result.restricted_base_try, dec("666666.67"));
    assert_eq!(result.fgk_kkeg_try, dec("66666.67"));
    assert_eq!(result.deductible_financing_expenses_try, dec("933333.33"));
}

#[test]
fn fgk_is_zero_when_equity_greater_than_or_equal_to_foreign_liabilities() {
    let equal_input = FgkInput {
        equity_try: dec("500000.00"),
        foreign_liabilities_try: dec("500000.00"),
        total_financing_expenses_try: dec("120000.00"),
    };
    let equal_res = calculate_fgk(&equal_input);
    assert_eq!(equal_res.excess_liabilities_try, dec("0"));
    assert_eq!(equal_res.excess_ratio, dec("0"));
    assert_eq!(equal_res.restricted_base_try, dec("0"));
    assert_eq!(equal_res.fgk_kkeg_try, dec("0"));
    assert_eq!(
        equal_res.deductible_financing_expenses_try,
        dec("120000.00")
    );

    let higher_equity = FgkInput {
        equity_try: dec("800000.00"),
        foreign_liabilities_try: dec("500000.00"),
        total_financing_expenses_try: dec("120000.00"),
    };
    let higher_res = calculate_fgk(&higher_equity);
    assert_eq!(higher_res.fgk_kkeg_try, dec("0"));
    assert_eq!(
        higher_res.deductible_financing_expenses_try,
        dec("120000.00")
    );
}

#[test]
fn asgari_kv_10_percent_overrides_lower_regular_kv_when_prior_year_losses_reduce_regular_base() {
    // Commercial profit = 1_000_000, KKEG = 200_000 -> Pre-deduction profit = 1_200_000
    // Prior year losses = 1_000_000 (reduces regular KV base, does NOT reduce Asgari KV base!)
    // Regular tax base = 1_200_000 - 1_000_000 = 200_000 -> Regular KV @ 25% = 50_000.00
    // Asgari KV base = 1_200_000 - 0 = 1_200_000 -> Asgari KV @ 10% = 120_000.00
    // Since 120_000 > 50_000, Asgari KV is triggered and final payable = 120_000.00.
    let input = CorporateTaxInput {
        commercial_profit_try: dec("1000000.00"),
        kkeg_try: dec("200000.00"),
        exemptions_and_deductions_try: dec("0.00"),
        prior_year_losses_try: dec("1000000.00"),
        asgari_kv_exempt_deductions_try: dec("0.00"),
        export_profit_try: dec("0.00"),
        manufacturing_profit_try: dec("0.00"),
        standard_rate: dec("0.25"),
    };

    let result = calculate_corporate_tax(&input);

    assert_eq!(result.regular_tax_base_try, dec("200000.00"));
    assert_eq!(result.calculated_regular_kv_try, dec("50000.00"));
    assert_eq!(result.asgari_tax_base_try, dec("1200000.00"));
    assert_eq!(result.asgari_kv_try, dec("120000.00"));
    assert!(result.asgari_kv_triggered);
    assert_eq!(result.final_kv_payable_try, dec("120000.00"));
}

#[test]
fn asgari_kv_respects_exempt_deductions_like_istirak_kazanci() {
    // Commercial profit = 1_000_000, KKEG = 0
    // Exemptions = 600_000 (of which 600_000 is iştirak kazancı, also exempt from Asgari KV!)
    // Prior year losses = 300_000
    // Regular base = 1_000_000 - 600_000 - 300_000 = 100_000 -> Regular KV @ 25% = 25_000.00
    // Asgari base = 1_000_000 - 600_000 = 400_000 -> Asgari KV @ 10% = 40_000.00
    let input = CorporateTaxInput {
        commercial_profit_try: dec("1000000.00"),
        kkeg_try: dec("0.00"),
        exemptions_and_deductions_try: dec("600000.00"),
        prior_year_losses_try: dec("300000.00"),
        asgari_kv_exempt_deductions_try: dec("600000.00"),
        export_profit_try: dec("0.00"),
        manufacturing_profit_try: dec("0.00"),
        standard_rate: dec("0.25"),
    };

    let result = calculate_corporate_tax(&input);

    assert_eq!(result.regular_tax_base_try, dec("100000.00"));
    assert_eq!(result.calculated_regular_kv_try, dec("25000.00"));
    assert_eq!(result.asgari_tax_base_try, dec("400000.00"));
    assert_eq!(result.asgari_kv_try, dec("40000.00"));
    assert!(result.asgari_kv_triggered);
    assert_eq!(result.final_kv_payable_try, dec("40000.00"));
}

#[test]
fn export_5pt_and_manufacturing_1pt_discounts_reduce_regular_kv_correctly() {
    // Commercial profit = 1_000_000, no KKEG/deductions/losses -> Regular base = 1_000_000
    // Export profit = 400_000 @ (25% - 5%) = 20% -> 80_000.00
    // Manufacturing profit = 300_000 @ (25% - 1%) = 24% -> 72_000.00
    // General profit = 300_000 @ 25% -> 75_000.00
    // Total regular KV = 227_000.00
    // Asgari KV = 1_000_000 * 10% = 100_000.00 (not triggered)
    let input = CorporateTaxInput {
        commercial_profit_try: dec("1000000.00"),
        export_profit_try: dec("400000.00"),
        manufacturing_profit_try: dec("300000.00"),
        ..Default::default()
    };

    let result = calculate_corporate_tax(&input);

    assert_eq!(result.export_rate, dec("0.20"));
    assert_eq!(result.manufacturing_rate, dec("0.24"));
    assert_eq!(result.standard_rate, dec("0.25"));
    assert_eq!(result.export_tax_base_try, dec("400000.00"));
    assert_eq!(result.manufacturing_tax_base_try, dec("300000.00"));
    assert_eq!(result.general_tax_base_try, dec("300000.00"));
    assert_eq!(result.export_kv_try, dec("80000.00"));
    assert_eq!(result.manufacturing_kv_try, dec("72000.00"));
    assert_eq!(result.general_kv_try, dec("75000.00"));
    assert_eq!(result.calculated_regular_kv_try, dec("227000.00"));
    assert_eq!(result.asgari_kv_try, dec("100000.00"));
    assert!(!result.asgari_kv_triggered);
    assert_eq!(result.final_kv_payable_try, dec("227000.00"));
}
