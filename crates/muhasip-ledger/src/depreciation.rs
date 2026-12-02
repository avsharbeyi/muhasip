use chrono::{Datelike, NaiveDate};
use muhasip_tax_params::TaxParameters;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::rounding::round2;
use crate::LedgerError;

/// Turkish tax election for ÖTV + KDV paid on acquisition of a brand-new passenger car.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OtvKdvElection {
    /// Expense ÖTV + KDV directly up to the statutory cap; depreciate base cost under `excl_tax` cap.
    ExpenseUpToCap,
    /// Capitalize ÖTV + KDV into 254 Taşıtlar; depreciate combined cost under `incl_tax` cap.
    CapitalizeTo254,
}

/// Input specification for fixed-asset depreciation and Turkish passenger-car kıst amortisman.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixedAssetInput {
    pub acquisition_date: NaiveDate,
    pub base_cost_try: Decimal,
    pub otv_kdv_try: Decimal,
    pub useful_life_years: u8,
    pub is_passenger_car: bool,
    pub is_second_hand: bool,
    pub is_passenger_car_cap_exempt: bool,
    pub otv_kdv_election: OtvKdvElection,
}

/// Single annual depreciation row separating deductible depreciation from KKEG cap excess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnualDepreciationRow {
    pub year: i32,
    pub months_counted: u8,
    pub total_depreciation_try: Decimal,
    pub deductible_try: Decimal,
    pub kkeg_try: Decimal,
}

/// Calculates the annual depreciation schedule in TRY at exact kuruş precision.
///
/// For non-exempt passenger cars (`is_passenger_car && !is_passenger_car_cap_exempt`):
/// - Enforces VUK md. 320 kıst amortisman: acquisition month counts as a full month
///   (`year1_months = 13 - month`), and the unamortized months of Year 1 roll into the final year.
/// - Enforces GVK md. 40/7 statutory depreciation cap (`excl_tax` for `ExpenseUpToCap`,
///   `incl_tax` for `CapitalizeTo254`), placing cap excess into `kkeg_try`.
/// - Rejects `ExpenseUpToCap` on second-hand passenger cars (`SecondHandCannotExpenseOtvKdv`).
pub fn calculate_depreciation_schedule(
    asset: &FixedAssetInput,
    params: &TaxParameters,
) -> Result<Vec<AnnualDepreciationRow>, LedgerError> {
    if asset.is_second_hand && asset.otv_kdv_election == OtvKdvElection::ExpenseUpToCap {
        return Err(LedgerError::SecondHandCannotExpenseOtvKdv);
    }

    if asset.useful_life_years == 0 {
        return Err(LedgerError::InvalidAsset(
            "useful_life_years must be at least 1".to_string(),
        ));
    }
    if asset.base_cost_try <= Decimal::ZERO {
        return Err(LedgerError::InvalidAsset(
            "base_cost_try must be positive".to_string(),
        ));
    }
    if asset.otv_kdv_try < Decimal::ZERO {
        return Err(LedgerError::InvalidAsset(
            "otv_kdv_try cannot be negative".to_string(),
        ));
    }

    let depreciable_base = match asset.otv_kdv_election {
        OtvKdvElection::ExpenseUpToCap => round2(asset.base_cost_try),
        OtvKdvElection::CapitalizeTo254 => round2(asset.base_cost_try + asset.otv_kdv_try),
    };

    let apply_passenger_car_rules = asset.is_passenger_car && !asset.is_passenger_car_cap_exempt;
    let n = usize::from(asset.useful_life_years);
    let start_year = asset.acquisition_date.year();

    let (year1_months, final_year_months) = if apply_passenger_car_rules && n > 1 {
        let y1 = (13 - asset.acquisition_date.month()) as u8;
        let rem = 12 - y1;
        (y1, 12 + rem)
    } else {
        (12u8, 12u8)
    };

    let total_schedule = build_raw_schedule(
        depreciable_base,
        asset.useful_life_years,
        apply_passenger_car_rules,
        year1_months,
    );

    let deductible_schedule = if apply_passenger_car_rules {
        let cap = match asset.otv_kdv_election {
            OtvKdvElection::ExpenseUpToCap => params.passenger_car_depr_cap_excl_tax_try,
            OtvKdvElection::CapitalizeTo254 => params.passenger_car_depr_cap_incl_tax_try,
        };
        let capped_base = depreciable_base.min(round2(cap));
        build_raw_schedule(
            capped_base,
            asset.useful_life_years,
            apply_passenger_car_rules,
            year1_months,
        )
    } else {
        total_schedule.clone()
    };

    let mut rows = Vec::with_capacity(n);
    for idx in 0..n {
        let months_counted = if n == 1 {
            12
        } else if idx == 0 {
            year1_months
        } else if idx == n - 1 {
            final_year_months
        } else {
            12
        };

        let total_depreciation_try = total_schedule[idx];
        let deductible_try = deductible_schedule[idx].min(total_depreciation_try);
        let kkeg_try = total_depreciation_try - deductible_try;

        rows.push(AnnualDepreciationRow {
            year: start_year + idx as i32,
            months_counted,
            total_depreciation_try,
            deductible_try,
            kkeg_try,
        });
    }

    Ok(rows)
}

fn build_raw_schedule(
    base: Decimal,
    useful_life_years: u8,
    use_kist: bool,
    year1_months: u8,
) -> Vec<Decimal> {
    let n = usize::from(useful_life_years);
    if n == 1 {
        return vec![base];
    }

    let years_dec = Decimal::from(useful_life_years);
    let mut amounts = Vec::with_capacity(n);
    let mut accumulated = Decimal::ZERO;

    for idx in 0..n {
        let amount = if idx == n - 1 {
            base - accumulated
        } else if idx == 0 && use_kist {
            let denom = Decimal::from(12u32 * u32::from(useful_life_years));
            round2(base * Decimal::from(year1_months) / denom)
        } else {
            round2(base / years_dec)
        };
        accumulated += amount;
        amounts.push(amount);
    }

    amounts
}
