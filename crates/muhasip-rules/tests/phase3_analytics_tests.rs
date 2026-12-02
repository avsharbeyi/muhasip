use chrono::NaiveDate;
use muhasip_rules::{
    analyze_financial_risks, analyze_sgk_incentives, simulate_passenger_car_purchase,
    simulate_sahis_vs_ltd, FinancialRiskInput, SgkEmployeeInput,
};
use muhasip_tax_params::TaxParameters;
use rust_decimal::Decimal;

fn dec(val: i64, scale: u32) -> Decimal {
    Decimal::new(val, scale)
}

fn params_2026() -> TaxParameters {
    TaxParameters {
        effective_from: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        vat_rates: vec![dec(1, 2), dec(10, 2), dec(20, 2)],
        passenger_car_deductible_ratio: dec(70, 2),
        passenger_car_kkeg_ratio: dec(30, 2),
        passenger_car_monthly_rent_cap_try: dec(49000, 0),
        passenger_car_otv_kdv_expense_cap_try: dec(1200000, 0),
        passenger_car_depr_cap_excl_tax_try: dec(1380000, 0),
        passenger_car_depr_cap_incl_tax_try: dec(2600000, 0),
        fixed_asset_direct_expense_limit_try: dec(12000, 0),
        rent_withholding_rate: dec(20, 2),
        smm_withholding_rate: dec(20, 2),
    }
}

#[test]
fn sgk_incentives_picks_highest_savings_across_5510_and_6111() {
    let employees = vec![
        // Manufacturing regular employee -> 5510 (5% of 40,000 = 2,000/mo)
        SgkEmployeeInput {
            full_name: "Ahmet Yilmaz".to_string(),
            gross_wage_try: dec(4000000, 2),
            is_manufacturing_sector: true,
            is_additional_hire_6111: false,
            is_young_or_female: false,
        },
        // Non-manufacturing regular employee -> 5510 (4% of 50,000 = 2,000/mo)
        SgkEmployeeInput {
            full_name: "Mehmet Demir".to_string(),
            gross_wage_try: dec(5000000, 2),
            is_manufacturing_sector: false,
            is_additional_hire_6111: false,
            is_young_or_female: false,
        },
        // Eligible for 6111 -> 15.5% of 40,000 = 6,200/mo (beats 5510 5% = 2,000/mo)
        SgkEmployeeInput {
            full_name: "Ayse Kaya".to_string(),
            gross_wage_try: dec(4000000, 2),
            is_manufacturing_sector: true,
            is_additional_hire_6111: true,
            is_young_or_female: true,
        },
    ];

    let report = analyze_sgk_incentives(&employees);
    assert_eq!(report.employee_count, 3);
    assert_eq!(report.recommendations.len(), 3);

    assert_eq!(report.recommendations[0].recommended_law, "5510");
    assert_eq!(report.recommendations[0].monthly_savings_try, dec(200000, 2));
    assert_eq!(report.recommendations[0].annual_savings_try, dec(2400000, 2));

    assert_eq!(report.recommendations[1].recommended_law, "5510");
    assert_eq!(report.recommendations[1].monthly_savings_try, dec(200000, 2));
    assert_eq!(report.recommendations[1].annual_savings_try, dec(2400000, 2));

    assert_eq!(report.recommendations[2].recommended_law, "6111");
    assert_eq!(report.recommendations[2].monthly_savings_try, dec(620000, 2));
    assert_eq!(report.recommendations[2].annual_savings_try, dec(7440000, 2));

    assert_eq!(report.total_monthly_savings_try, dec(1020000, 2));
    assert_eq!(report.total_annual_savings_try, dec(12240000, 2));
}

#[test]
fn financial_risk_computes_100_131_adat_interest_and_20_percent_vat() {
    let input = FinancialRiskInput {
        cash_100_balance_try: dec(35000000, 2),    // 350,000.00
        partner_131_balance_try: dec(20000000, 2), // 200,000.00
        bank_102_balance_try: dec(15000000, 2),    // 150,000.00
        carried_vat_190_try: dec(1000000, 2),      // 10,000.00
        monthly_sales_try: dec(50000000, 2),       // 500,000.00
        annual_adat_interest_rate: dec(48, 2),     // 48%
        days: 90,
        cash_safe_threshold_try: dec(5000000, 2), // 50,000.00
    };

    // Excess cash = 350,000 - 50,000 = 300,000
    // Partner 131 = 200,000
    // Adat principal = 500,000
    // Interest = round2(500,000 * 0.48 * 90 / 365) = round2(59178.08219...) = 59178.08
    // VAT (20%) = round2(59178.08 * 0.20) = 11835.62
    let report = analyze_financial_risks(&input);
    assert_eq!(report.adat_principal_try, dec(50000000, 2));
    assert_eq!(report.estimated_adat_interest_try, dec(5917808, 2));
    assert_eq!(report.estimated_adat_vat_try, dec(1183562, 2));

    let codes: Vec<&str> = report.alerts.iter().map(|a| a.code.as_str()).collect();
    assert!(codes.contains(&"KASA_100_EXCESS"));
    assert!(codes.contains(&"ORTAKLAR_131_ADAT"));
}

#[test]
fn passenger_car_purchase_simulator_compares_expense_up_to_cap_vs_capitalize() {
    let params = params_2026();
    // Base cost = 1,200,000 TRY; OTV + KDV = 1,500,000 TRY; bought in March (month 3 -> 10 months in Year 1)
    let sim = simulate_passenger_car_purchase(
        dec(1200000, 0),
        dec(1500000, 0),
        3,
        dec(25, 2),
        &params,
    );

    assert_eq!(sim.acquisition_month, 3);
    assert_eq!(sim.year1_months, 10);

    // ExpenseUpToCap:
    // Direct expense deductible = min(1,500,000, 1,200,000) = 1,200,000; KKEG = 300,000
    // Depr base = 1,200,000 (<= 1,380,000 cap) -> Year 1 depr = 1,200,000 * 10 / 60 = 200,000 deductible, 0 KKEG
    // Year 1 total deductible = 1,400,000; tax shield (25%) = 350,000
    assert_eq!(
        sim.expense_up_to_cap.year1_direct_expense_deductible_try,
        dec(120000000, 2)
    );
    assert_eq!(
        sim.expense_up_to_cap.year1_direct_expense_kkeg_try,
        dec(30000000, 2)
    );
    assert_eq!(
        sim.expense_up_to_cap.year1_depreciation_deductible_try,
        dec(20000000, 2)
    );
    assert_eq!(
        sim.expense_up_to_cap.year1_total_deductible_try,
        dec(140000000, 2)
    );
    assert_eq!(sim.expense_up_to_cap.year1_tax_shield_try, dec(35000000, 2));

    // CapitalizeTo254:
    // Combined = 2,700,000; total Year 1 depr = 2,700,000 * 10 / 60 = 450,000
    // Capped = min(2,700,000, 2,600,000) = 2,600,000; deductible Year 1 depr = round2(2,600,000 * 10 / 60) = 433,333.33
    // KKEG Year 1 = 450,000 - 433,333.33 = 16,666.67
    // Year 1 tax shield (25%) = round2(433,333.33 * 0.25) = 108,333.33
    assert_eq!(
        sim.capitalize_to_254.year1_total_deductible_try,
        dec(43333333, 2)
    );
    assert_eq!(sim.capitalize_to_254.year1_total_kkeg_try, dec(1666667, 2));
    assert_eq!(sim.capitalize_to_254.year1_tax_shield_try, dec(10833333, 2));

    assert_eq!(sim.recommended_option, "ExpenseUpToCap");
    assert_eq!(sim.year1_tax_shield_advantage_try, dec(24166667, 2));
}

#[test]
fn sahis_vs_ltd_recommends_sahis_at_low_profit_and_limited_at_high_profit() {
    // Low profit: 300,000 TRY
    // Sahis GV (2026 brackets): 190,000*15% (28,500) + 110,000*20% (22,000) = 50,500
    // Ltd KV (25%): 75,000 (with 0% dividend withholding)
    let low = simulate_sahis_vs_ltd(dec(30000000, 2), dec(25, 2), Decimal::ZERO);
    assert_eq!(low.sahis_income_tax_try, dec(5050000, 2));
    assert_eq!(low.ltd_corporate_tax_try, dec(7500000, 2));
    assert_eq!(low.ltd_total_tax_try, dec(7500000, 2));
    assert_eq!(low.recommended_entity, "Sahis");
    assert_eq!(low.tax_difference_try, dec(2450000, 2));

    // High profit: 6,000,000 TRY, KV 25%, dividend stopaj 10%
    // Sahis GV:
    //   190,000 * 15% = 28,500
    //   210,000 * 20% = 42,000
    //   600,000 * 27% = 162,000
    // 4,300,000 * 35% = 1,505,000
    //   700,000 * 40% = 280,000
    // Total Sahis = 2,017,500
    // Ltd: KV = 1,500,000; post-KV = 4,500,000; 10% stopaj = 450,000; total = 1,950,000
    let high = simulate_sahis_vs_ltd(dec(600000000, 2), dec(25, 2), dec(10, 2));
    assert_eq!(high.sahis_income_tax_try, dec(201750000, 2));
    assert_eq!(high.ltd_corporate_tax_try, dec(150000000, 2));
    assert_eq!(high.ltd_dividend_withholding_try, dec(45000000, 2));
    assert_eq!(high.ltd_total_tax_try, dec(195000000, 2));
    assert_eq!(high.recommended_entity, "Limited");
    assert_eq!(high.tax_difference_try, dec(6750000, 2));
}
