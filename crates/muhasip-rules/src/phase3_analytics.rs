use muhasip_tax_params::TaxParameters;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

/// 5510 Sayılı Kanun md. 81/ı manufacturing sector employer discount (5%).
pub const SGK_5510_MANUFACTURING_RATE: Decimal = Decimal::from_parts(5, 0, 0, false, 2);

/// 5510 Sayılı Kanun non-manufacturing employer discount (4%).
pub const SGK_5510_NON_MANUFACTURING_RATE: Decimal = Decimal::from_parts(4, 0, 0, false, 2);

/// 6111 Sayılı Kanun additional young/female hire employer share incentive (15.5%).
pub const SGK_6111_EMPLOYER_SHARE_RATE: Decimal = Decimal::from_parts(155, 0, 0, false, 3);

/// Standard Turkish VAT rate applied to Kasa (100) / Ortaklar (131) Adat interest (20%).
pub const ADAT_VAT_RATE: Decimal = Decimal::from_parts(20, 0, 0, false, 2);

/// Standard passenger car useful life in months (5 years = 60 months).
const PASSENGER_CAR_USEFUL_LIFE_MONTHS: u32 = 60;

fn round2(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn round4(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(4, RoundingStrategy::MidpointAwayFromZero)
}

// ============================================================================
// 1. SGK Incentive Analyzer (5510 / 6111)
// ============================================================================

/// Employee input for Turkish SGK employer incentive optimization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SgkEmployeeInput {
    pub full_name: String,
    pub gross_wage_try: Decimal,
    pub is_manufacturing_sector: bool,
    pub is_additional_hire_6111: bool,
    pub is_young_or_female: bool,
}

/// Optimal SGK incentive recommendation for a single employee.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SgkIncentiveRecommendation {
    pub full_name: String,
    pub recommended_law: String,
    pub monthly_savings_try: Decimal,
    pub annual_savings_try: Decimal,
    pub reason: String,
}

/// Aggregated SGK incentive optimization report across a company's payroll.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SgkIncentiveReport {
    pub employee_count: usize,
    pub total_monthly_savings_try: Decimal,
    pub total_annual_savings_try: Decimal,
    pub recommendations: Vec<SgkIncentiveRecommendation>,
}

/// Analyzes employees and picks the highest-savings Turkish SGK incentive law:
/// - **5510**: 5% employer discount for manufacturing sector, 4% for non-manufacturing.
/// - **6111**: 15.5% employer share discount when `is_additional_hire_6111 && is_young_or_female`.
pub fn analyze_sgk_incentives(employees: &[SgkEmployeeInput]) -> SgkIncentiveReport {
    let mut recommendations = Vec::with_capacity(employees.len());
    let mut total_monthly = Decimal::ZERO;
    let mut total_annual = Decimal::ZERO;

    for emp in employees {
        let gross = emp.gross_wage_try.max(Decimal::ZERO);
        let rate_5510 = if emp.is_manufacturing_sector {
            SGK_5510_MANUFACTURING_RATE
        } else {
            SGK_5510_NON_MANUFACTURING_RATE
        };
        let savings_5510 = round2(gross * rate_5510);

        let savings_6111 = if emp.is_additional_hire_6111 && emp.is_young_or_female {
            round2(gross * SGK_6111_EMPLOYER_SHARE_RATE)
        } else {
            Decimal::ZERO
        };

        let (recommended_law, monthly_savings_try, reason) = if savings_6111 > savings_5510 {
            (
                "6111".to_string(),
                savings_6111,
                "6111 Sayılı Kanun ilave genç/kadın istihdamı (%15.5 işveren hissesi) en yüksek tasarrufu sağlar."
                    .to_string(),
            )
        } else if savings_5510 > Decimal::ZERO {
            let pct_label = if emp.is_manufacturing_sector {
                "%5 (imalat sektörü)"
            } else {
                "%4 (imalat dışı)"
            };
            (
                "5510".to_string(),
                savings_5510,
                format!(
                    "5510 Sayılı Kanun {pct_label} düzenli ödeme işveren indirimi uygulanır."
                ),
            )
        } else {
            (
                "NONE".to_string(),
                Decimal::ZERO,
                "Brüt ücret sıfır olduğundan teşvik hesaplanmadı.".to_string(),
            )
        };

        let annual_savings_try = round2(monthly_savings_try * Decimal::from(12u32));
        total_monthly += monthly_savings_try;
        total_annual += annual_savings_try;

        recommendations.push(SgkIncentiveRecommendation {
            full_name: emp.full_name.clone(),
            recommended_law,
            monthly_savings_try,
            annual_savings_try,
            reason,
        });
    }

    SgkIncentiveReport {
        employee_count: employees.len(),
        total_monthly_savings_try: round2(total_monthly),
        total_annual_savings_try: round2(total_annual),
        recommendations,
    }
}

// ============================================================================
// 2. Kasa (100) / Ortaklar (131) Adat & Financial Risk Engine
// ============================================================================

/// Balance sheet snapshot inputs for Turkish SMMM financial risk & Adat calculation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialRiskInput {
    pub cash_100_balance_try: Decimal,
    pub partner_131_balance_try: Decimal,
    pub bank_102_balance_try: Decimal,
    pub carried_vat_190_try: Decimal,
    pub monthly_sales_try: Decimal,
    pub annual_adat_interest_rate: Decimal,
    pub days: u32,
    pub cash_safe_threshold_try: Decimal,
}

/// Single audit/tax risk alert emitted by the financial risk engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialRiskAlert {
    pub code: String,
    pub severity: String,
    pub title: String,
    pub detail: String,
    pub estimated_tax_exposure_try: Decimal,
}

/// Aggregated Adat interest/VAT calculation and financial risk alerts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialRiskReport {
    pub adat_principal_try: Decimal,
    pub estimated_adat_interest_try: Decimal,
    pub estimated_adat_vat_try: Decimal,
    pub alerts: Vec<FinancialRiskAlert>,
}

/// Computes Kasa (100) / Ortaklar (131) Adat interest, %20 KDV, and financial audit risk alerts.
///
/// - `adat_principal = max(0, cash_100 - cash_safe_threshold) + max(0, partner_131)`
/// - `estimated_adat_interest = round2(adat_principal * annual_rate * days / 365)`
/// - `estimated_adat_vat = round2(estimated_adat_interest * 0.20)`
pub fn analyze_financial_risks(input: &FinancialRiskInput) -> FinancialRiskReport {
    let safe_threshold = input.cash_safe_threshold_try.max(Decimal::ZERO);
    let excess_cash = (input.cash_100_balance_try - safe_threshold).max(Decimal::ZERO);
    let partner_131 = input.partner_131_balance_try.max(Decimal::ZERO);

    let adat_principal_try = round2(excess_cash + partner_131);
    let annual_rate = input.annual_adat_interest_rate.max(Decimal::ZERO);
    let days_dec = Decimal::from(input.days);
    let year_days = Decimal::from(365u32);

    let estimated_adat_interest_try = round2(adat_principal_try * annual_rate * days_dec / year_days);
    let estimated_adat_vat_try = round2(estimated_adat_interest_try * ADAT_VAT_RATE);

    let kv_rate = Decimal::new(25, 2);
    let mut alerts = Vec::new();

    if input.cash_100_balance_try < Decimal::ZERO {
        alerts.push(FinancialRiskAlert {
            code: "KASA_100_NEGATIVE".to_string(),
            severity: "CRITICAL".to_string(),
            title: "100 Kasa Ters (Alacak) Bakiye".to_string(),
            detail: format!(
                "100 Kasa hesabı {} TRY ile ters bakiye vermektedir; VUK kapsamında kayıt dışı tahsilat/re'sen takdir riski taşır.",
                round2(input.cash_100_balance_try)
            ),
            estimated_tax_exposure_try: Decimal::ZERO,
        });
    } else if excess_cash > Decimal::ZERO {
        let cash_interest = round2(excess_cash * annual_rate * days_dec / year_days);
        let cash_vat = round2(cash_interest * ADAT_VAT_RATE);
        let cash_kv = round2(cash_interest * kv_rate);
        alerts.push(FinancialRiskAlert {
            code: "KASA_100_EXCESS".to_string(),
            severity: "HIGH".to_string(),
            title: "100 Kasa Fazlalığı — Adat Riski".to_string(),
            detail: format!(
                "100 Kasa bakiyesi güvenli eşiği {} TRY aşmaktadır. {} gün için tahmini adat faizi {} TRY, %20 KDV {} TRY.",
                round2(excess_cash),
                input.days,
                cash_interest,
                cash_vat
            ),
            estimated_tax_exposure_try: round2(cash_kv + cash_vat),
        });
    }

    if partner_131 > Decimal::ZERO {
        let partner_interest = round2(partner_131 * annual_rate * days_dec / year_days);
        let partner_vat = round2(partner_interest * ADAT_VAT_RATE);
        let partner_kv = round2(partner_interest * kv_rate);
        alerts.push(FinancialRiskAlert {
            code: "ORTAKLAR_131_ADAT".to_string(),
            severity: "HIGH".to_string(),
            title: "131 Ortaklardan Alacaklar — Örtülü Kazanç / Adat Riski".to_string(),
            detail: format!(
                "131 Ortaklar borç bakiyesi {} TRY (KVK md. 13). {} gün için adat faizi {} TRY ve %20 KDV {} TRY fatura edilmelidir.",
                round2(partner_131),
                input.days,
                partner_interest,
                partner_vat
            ),
            estimated_tax_exposure_try: round2(partner_kv + partner_vat),
        });
    }

    if input.bank_102_balance_try < Decimal::ZERO {
        alerts.push(FinancialRiskAlert {
            code: "BANKA_102_NEGATIVE".to_string(),
            severity: "MEDIUM".to_string(),
            title: "102 Bankalar Ters Bakiye".to_string(),
            detail: format!(
                "102 Bankalar hesabı {} TRY negatif bakiye veriyor; eksik banka ekstresi veya KMH (300) virmanı kontrol edilmelidir.",
                round2(input.bank_102_balance_try)
            ),
            estimated_tax_exposure_try: Decimal::ZERO,
        });
    }

    if input.carried_vat_190_try > Decimal::ZERO
        && input.monthly_sales_try > Decimal::ZERO
        && input.carried_vat_190_try > round2(input.monthly_sales_try * Decimal::new(50, 2))
    {
        alerts.push(FinancialRiskAlert {
            code: "DEVREDEN_KDV_190_HIGH".to_string(),
            severity: "MEDIUM".to_string(),
            title: "190 Devreden KDV Yüksekliği".to_string(),
            detail: format!(
                "190 Devreden KDV ({} TRY), aylık satışların (%50 eşiği) üzerindedir; stok mutabakatı ve KDV iade uygunluğu incelenmelidir.",
                round2(input.carried_vat_190_try)
            ),
            estimated_tax_exposure_try: Decimal::ZERO,
        });
    }

    FinancialRiskReport {
        adat_principal_try,
        estimated_adat_interest_try,
        estimated_adat_vat_try,
        alerts,
    }
}

// ============================================================================
// 3. What-If Tax Simulators (Passenger Car Purchase & Şahıs vs. Limited)
// ============================================================================

/// Year-1 tax deductibility and shield summary for one passenger car accounting election.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarPurchaseOptionSummary {
    pub option_name: String,
    pub year1_direct_expense_deductible_try: Decimal,
    pub year1_direct_expense_kkeg_try: Decimal,
    pub year1_depreciation_deductible_try: Decimal,
    pub year1_depreciation_kkeg_try: Decimal,
    pub year1_total_deductible_try: Decimal,
    pub year1_total_kkeg_try: Decimal,
    pub year1_tax_shield_try: Decimal,
}

/// Side-by-side comparison of `ExpenseUpToCap` vs `CapitalizeTo254` for a brand-new passenger car.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarPurchaseSimulation {
    pub acquisition_month: u8,
    pub year1_months: u8,
    pub expense_up_to_cap: CarPurchaseOptionSummary,
    pub capitalize_to_254: CarPurchaseOptionSummary,
    pub recommended_option: String,
    pub year1_tax_shield_advantage_try: Decimal,
}

/// Compares Turkish GVK md. 40/1 & 40/7 passenger car purchase elections in Year 1
/// using VUK md. 320 kıst amortisman (`year1_months = 13 - month`, 5-year / 60-month life):
/// - `ExpenseUpToCap`: Direct expense ÖTV + KDV up to `passenger_car_otv_kdv_expense_cap_try`,
///   depreciate `base_cost_try` subject to `passenger_car_depr_cap_excl_tax_try`.
/// - `CapitalizeTo254`: Capitalize `base_cost_try + otv_kdv_try` into 254 Taşıtlar,
///   depreciate combined cost subject to `passenger_car_depr_cap_incl_tax_try`.
pub fn simulate_passenger_car_purchase(
    base_cost_try: Decimal,
    otv_kdv_try: Decimal,
    acquisition_month: u8,
    corporate_tax_rate: Decimal,
    params: &TaxParameters,
) -> CarPurchaseSimulation {
    let month = acquisition_month.clamp(1, 12);
    let year1_months = 13 - month;
    let base_cost = round2(base_cost_try.max(Decimal::ZERO));
    let otv_kdv = round2(otv_kdv_try.max(Decimal::ZERO));
    let kv_rate = corporate_tax_rate.max(Decimal::ZERO);

    let y1_months_dec = Decimal::from(year1_months);
    let life_months_dec = Decimal::from(PASSENGER_CAR_USEFUL_LIFE_MONTHS);

    // Option A: ExpenseUpToCap
    let direct_deductible = round2(otv_kdv.min(round2(params.passenger_car_otv_kdv_expense_cap_try)));
    let direct_kkeg = round2(otv_kdv - direct_deductible);

    let opt_a_total_depr = round2(base_cost * y1_months_dec / life_months_dec);
    let opt_a_capped_base = base_cost.min(round2(params.passenger_car_depr_cap_excl_tax_try));
    let opt_a_deductible_depr =
        round2(opt_a_capped_base * y1_months_dec / life_months_dec).min(opt_a_total_depr);
    let opt_a_kkeg_depr = opt_a_total_depr - opt_a_deductible_depr;

    let opt_a_total_deductible = round2(direct_deductible + opt_a_deductible_depr);
    let opt_a_total_kkeg = round2(direct_kkeg + opt_a_kkeg_depr);
    let opt_a_tax_shield = round2(opt_a_total_deductible * kv_rate);

    let expense_up_to_cap = CarPurchaseOptionSummary {
        option_name: "ExpenseUpToCap".to_string(),
        year1_direct_expense_deductible_try: direct_deductible,
        year1_direct_expense_kkeg_try: direct_kkeg,
        year1_depreciation_deductible_try: opt_a_deductible_depr,
        year1_depreciation_kkeg_try: opt_a_kkeg_depr,
        year1_total_deductible_try: opt_a_total_deductible,
        year1_total_kkeg_try: opt_a_total_kkeg,
        year1_tax_shield_try: opt_a_tax_shield,
    };

    // Option B: CapitalizeTo254
    let combined_cost = round2(base_cost + otv_kdv);
    let opt_b_total_depr = round2(combined_cost * y1_months_dec / life_months_dec);
    let opt_b_capped_base = combined_cost.min(round2(params.passenger_car_depr_cap_incl_tax_try));
    let opt_b_deductible_depr =
        round2(opt_b_capped_base * y1_months_dec / life_months_dec).min(opt_b_total_depr);
    let opt_b_kkeg_depr = opt_b_total_depr - opt_b_deductible_depr;
    let opt_b_tax_shield = round2(opt_b_deductible_depr * kv_rate);

    let capitalize_to_254 = CarPurchaseOptionSummary {
        option_name: "CapitalizeTo254".to_string(),
        year1_direct_expense_deductible_try: Decimal::ZERO,
        year1_direct_expense_kkeg_try: Decimal::ZERO,
        year1_depreciation_deductible_try: opt_b_deductible_depr,
        year1_depreciation_kkeg_try: opt_b_kkeg_depr,
        year1_total_deductible_try: opt_b_deductible_depr,
        year1_total_kkeg_try: opt_b_kkeg_depr,
        year1_tax_shield_try: opt_b_tax_shield,
    };

    let (recommended_option, year1_tax_shield_advantage_try) =
        if expense_up_to_cap.year1_tax_shield_try >= capitalize_to_254.year1_tax_shield_try {
            (
                "ExpenseUpToCap".to_string(),
                round2(
                    expense_up_to_cap.year1_tax_shield_try - capitalize_to_254.year1_tax_shield_try,
                ),
            )
        } else {
            (
                "CapitalizeTo254".to_string(),
                round2(
                    capitalize_to_254.year1_tax_shield_try - expense_up_to_cap.year1_tax_shield_try,
                ),
            )
        };

    CarPurchaseSimulation {
        acquisition_month: month,
        year1_months,
        expense_up_to_cap,
        capitalize_to_254,
        recommended_option,
        year1_tax_shield_advantage_try,
    }
}

/// Comparison result between Turkish Sole Proprietorship (Şahıs) and Limited Company (Ltd. Şti.).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityComparisonSimulation {
    pub annual_net_profit_try: Decimal,
    pub sahis_income_tax_try: Decimal,
    pub sahis_effective_rate: Decimal,
    pub ltd_corporate_tax_try: Decimal,
    pub ltd_dividend_withholding_try: Decimal,
    pub ltd_total_tax_try: Decimal,
    pub ltd_effective_rate: Decimal,
    pub recommended_entity: String,
    pub tax_difference_try: Decimal,
}

/// Computes progressive 2026 Turkish Gelir Vergisi (GVK md. 103 non-wage brackets:
/// 15% up to 190k, 20% up to 400k, 27% up to 1M, 35% up to 5.3M, 40% above 5.3M)
/// vs. Limited Company (Corporate Tax + optional dividend withholding on post-KV profit).
pub fn simulate_sahis_vs_ltd(
    annual_net_profit_try: Decimal,
    corporate_tax_rate: Decimal,
    dividend_withholding_rate: Decimal,
) -> EntityComparisonSimulation {
    let profit = round2(annual_net_profit_try.max(Decimal::ZERO));
    let kv_rate = corporate_tax_rate.max(Decimal::ZERO);
    let div_rate = dividend_withholding_rate.max(Decimal::ZERO);

    let sahis_income_tax_try = calculate_progressive_gelir_vergisi_2026(profit);

    let ltd_corporate_tax_try = round2(profit * kv_rate);
    let post_kv_profit = (profit - ltd_corporate_tax_try).max(Decimal::ZERO);
    let ltd_dividend_withholding_try = round2(post_kv_profit * div_rate);
    let ltd_total_tax_try = round2(ltd_corporate_tax_try + ltd_dividend_withholding_try);

    let (sahis_effective_rate, ltd_effective_rate) = if profit > Decimal::ZERO {
        (
            round4(sahis_income_tax_try / profit),
            round4(ltd_total_tax_try / profit),
        )
    } else {
        (Decimal::ZERO, Decimal::ZERO)
    };

    let (recommended_entity, tax_difference_try) = if sahis_income_tax_try <= ltd_total_tax_try {
        (
            "Sahis".to_string(),
            round2(ltd_total_tax_try - sahis_income_tax_try),
        )
    } else {
        (
            "Limited".to_string(),
            round2(sahis_income_tax_try - ltd_total_tax_try),
        )
    };

    EntityComparisonSimulation {
        annual_net_profit_try: profit,
        sahis_income_tax_try,
        sahis_effective_rate,
        ltd_corporate_tax_try,
        ltd_dividend_withholding_try,
        ltd_total_tax_try,
        ltd_effective_rate,
        recommended_entity,
        tax_difference_try,
    }
}

fn calculate_progressive_gelir_vergisi_2026(profit: Decimal) -> Decimal {
    if profit <= Decimal::ZERO {
        return Decimal::ZERO;
    }

    // 2026 Turkish Gelir Vergisi non-wage (ticari kazanç) progressive brackets:
    // 0 - 190,000: 15%
    // 190,000 - 400,000: 20%
    // 400,000 - 1,000,000: 27%
    // 1,000,000 - 5,300,000: 35%
    // > 5,300,000: 40%
    let brackets: [(Option<Decimal>, Decimal); 5] = [
        (Some(Decimal::new(190_000, 0)), Decimal::new(15, 2)),
        (Some(Decimal::new(400_000, 0)), Decimal::new(20, 2)),
        (Some(Decimal::new(1_000_000, 0)), Decimal::new(27, 2)),
        (Some(Decimal::new(5_300_000, 0)), Decimal::new(35, 2)),
        (None, Decimal::new(40, 2)),
    ];

    let mut total_tax = Decimal::ZERO;
    let mut lower = Decimal::ZERO;

    for (upper_opt, rate) in brackets {
        if profit <= lower {
            break;
        }
        let slice = match upper_opt {
            Some(upper) => profit.min(upper) - lower,
            None => profit - lower,
        };
        if slice > Decimal::ZERO {
            total_tax += slice * rate;
        }
        if let Some(upper) = upper_opt {
            lower = upper;
        }
    }

    round2(total_tax)
}
