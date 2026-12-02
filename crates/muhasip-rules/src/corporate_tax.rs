use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

/// Default Turkish corporate tax rate (25% — KVK md. 32).
pub const DEFAULT_STANDARD_KV_RATE: Decimal = Decimal::from_parts(25, 0, 0, false, 2);

/// Export income corporate tax rate discount (5 percentage points — KVK md. 32/7).
pub const EXPORT_DISCOUNT_POINTS: Decimal = Decimal::from_parts(5, 0, 0, false, 2);

/// Manufacturing income corporate tax rate discount (1 percentage point — KVK md. 32/8).
pub const MANUFACTURING_DISCOUNT_POINTS: Decimal = Decimal::from_parts(1, 0, 0, false, 2);

/// Domestic Minimum Corporate Tax rate (10% — 7524 Sayılı Kanun, KVK md. 32/C).
pub const ASGARI_KV_RATE: Decimal = Decimal::from_parts(10, 0, 0, false, 2);

/// Financing Expense Restriction KKEG rate (10% — KVK md. 11/1-i).
pub const FGK_KKEG_RATE: Decimal = Decimal::from_parts(10, 0, 0, false, 2);

fn round2(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Input parameters for Finansman Gider Kısıtlaması (FGK — KVK md. 11/1-i).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FgkInput {
    /// Total equity (Öz Kaynaklar) in TRY.
    pub equity_try: Decimal,
    /// Total foreign liabilities (Yabancı Kaynaklar) in TRY.
    pub foreign_liabilities_try: Decimal,
    /// Total financing expenses subject to FGK in TRY.
    pub total_financing_expenses_try: Decimal,
}

/// Result of Finansman Gider Kısıtlaması (FGK — 10% KKEG on excess portion).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FgkResult {
    /// Portion of foreign liabilities exceeding equity (`max(0, foreign_liabilities - max(0, equity))`).
    pub excess_liabilities_try: Decimal,
    /// Full-precision ratio `excess_liabilities / foreign_liabilities` (not prematurely truncated).
    pub excess_ratio: Decimal,
    /// Financing expenses attributable to the excess foreign liabilities (`round2(expenses * excess_ratio)`).
    pub restricted_base_try: Decimal,
    /// Disallowable financing expense (10% KKEG: `round2(restricted_base * 0.10)`).
    pub fgk_kkeg_try: Decimal,
    /// Remaining tax-deductible financing expenses (`round2(expenses) - fgk_kkeg_try`).
    pub deductible_financing_expenses_try: Decimal,
}

/// Calculates Finansman Gider Kısıtlaması (FGK — KVK md. 11/1-i, 10% KKEG).
///
/// Applies only when `foreign_liabilities_try > equity_try`. Uses full `Decimal`
/// precision for `excess_ratio = excess / foreign_liabilities` before rounding
/// `restricted_base` and `fgk_kkeg_try` to 2 decimal places (`MidpointAwayFromZero`).
pub fn calculate_fgk(input: &FgkInput) -> FgkResult {
    let total_expenses = round2(input.total_financing_expenses_try.max(Decimal::ZERO));

    if input.foreign_liabilities_try <= Decimal::ZERO
        || input.foreign_liabilities_try <= input.equity_try
        || total_expenses <= Decimal::ZERO
    {
        return FgkResult {
            excess_liabilities_try: Decimal::ZERO,
            excess_ratio: Decimal::ZERO,
            restricted_base_try: Decimal::ZERO,
            fgk_kkeg_try: Decimal::ZERO,
            deductible_financing_expenses_try: total_expenses,
        };
    }

    // Per KVK Genel Tebliği Seri No: 18, if equity is negative, 100% of foreign liabilities
    // exceed equity (excess_ratio is capped at 1).
    let effective_equity = input.equity_try.max(Decimal::ZERO);
    let excess_liabilities_try = round2(input.foreign_liabilities_try - effective_equity);
    let excess_ratio =
        (input.foreign_liabilities_try - effective_equity) / input.foreign_liabilities_try;
    let restricted_base_try = round2(input.total_financing_expenses_try * excess_ratio);
    let fgk_kkeg_try = round2(restricted_base_try * FGK_KKEG_RATE);
    let deductible_financing_expenses_try = total_expenses - fgk_kkeg_try;

    FgkResult {
        excess_liabilities_try,
        excess_ratio,
        restricted_base_try,
        fgk_kkeg_try,
        deductible_financing_expenses_try,
    }
}

/// Input parameters for Turkish Corporate Tax (Kurumlar Vergisi) including
/// export (5pt) / manufacturing (1pt) rate discounts and Domestic Minimum Corporate Tax
/// (Yurt İçi Asgari Kurumlar Vergisi 10% — 7524 Sayılı Kanun, KVK md. 32/C).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorporateTaxInput {
    /// Commercial balance sheet profit/loss (Ticari Bilanço Kârı / Zararı) in TRY.
    pub commercial_profit_try: Decimal,
    /// Non-deductible expenses (KKEG, including FGK KKEG if applicable) in TRY.
    pub kkeg_try: Decimal,
    /// Exemptions and deductions reducing the regular corporate tax base in TRY.
    pub exemptions_and_deductions_try: Decimal,
    /// Prior-year tax losses (Geçmiş Yıl Zararları) reducing regular base only (NOT Asgari KV base).
    pub prior_year_losses_try: Decimal,
    /// Exemptions/deductions explicitly deductible from the Asgari KV base (e.g., iştirak kazancı, emisyon primi).
    pub asgari_kv_exempt_deductions_try: Decimal,
    /// Profit eligible for the 5-percentage-point export discount (KVK md. 32/7) in TRY.
    pub export_profit_try: Decimal,
    /// Profit eligible for the 1-percentage-point manufacturing discount (KVK md. 32/8) in TRY.
    pub manufacturing_profit_try: Decimal,
    /// Standard corporate tax rate (default `0.25` = 25%).
    pub standard_rate: Decimal,
}

impl Default for CorporateTaxInput {
    fn default() -> Self {
        Self {
            commercial_profit_try: Decimal::ZERO,
            kkeg_try: Decimal::ZERO,
            exemptions_and_deductions_try: Decimal::ZERO,
            prior_year_losses_try: Decimal::ZERO,
            asgari_kv_exempt_deductions_try: Decimal::ZERO,
            export_profit_try: Decimal::ZERO,
            manufacturing_profit_try: Decimal::ZERO,
            standard_rate: DEFAULT_STANDARD_KV_RATE,
        }
    }
}

/// Detailed breakdown of Turkish Corporate Tax and Yurt İçi Asgari Kurumlar Vergisi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorporateTaxResult {
    pub regular_tax_base_try: Decimal,
    pub export_tax_base_try: Decimal,
    pub manufacturing_tax_base_try: Decimal,
    pub general_tax_base_try: Decimal,
    pub export_rate: Decimal,
    pub manufacturing_rate: Decimal,
    pub standard_rate: Decimal,
    pub export_kv_try: Decimal,
    pub manufacturing_kv_try: Decimal,
    pub general_kv_try: Decimal,
    pub calculated_regular_kv_try: Decimal,
    pub asgari_tax_base_try: Decimal,
    pub asgari_kv_try: Decimal,
    pub asgari_kv_triggered: bool,
    pub final_kv_payable_try: Decimal,
}

/// Calculates Turkish Corporate Tax (Kurumlar Vergisi) with export (5pt) and
/// manufacturing (1pt) discounts and enforces the 10% Domestic Minimum Corporate Tax
/// floor (Yurt İçi Asgari Kurumlar Vergisi — KVK md. 32/C).
pub fn calculate_corporate_tax(input: &CorporateTaxInput) -> CorporateTaxResult {
    let standard_rate = input.standard_rate.max(Decimal::ZERO);
    let export_rate = (standard_rate - EXPORT_DISCOUNT_POINTS).max(Decimal::ZERO);
    let manufacturing_rate = (standard_rate - MANUFACTURING_DISCOUNT_POINTS).max(Decimal::ZERO);

    let regular_tax_base_try = round2(
        (input.commercial_profit_try + input.kkeg_try
            - input.exemptions_and_deductions_try
            - input.prior_year_losses_try)
            .max(Decimal::ZERO),
    );

    let export_tax_base_try = round2(
        input
            .export_profit_try
            .max(Decimal::ZERO)
            .min(regular_tax_base_try),
    );
    let remaining_after_export = regular_tax_base_try - export_tax_base_try;
    let manufacturing_tax_base_try = round2(
        input
            .manufacturing_profit_try
            .max(Decimal::ZERO)
            .min(remaining_after_export),
    );
    let general_tax_base_try = remaining_after_export - manufacturing_tax_base_try;

    let export_kv_try = round2(export_tax_base_try * export_rate);
    let manufacturing_kv_try = round2(manufacturing_tax_base_try * manufacturing_rate);
    let general_kv_try = round2(general_tax_base_try * standard_rate);
    let calculated_regular_kv_try = export_kv_try + manufacturing_kv_try + general_kv_try;

    // Yurt İçi Asgari Kurumlar Vergisi (KVK md. 32/C):
    // Prior-year losses do NOT reduce the Asgari KV base; only statutory exempt deductions do.
    let asgari_tax_base_try = round2(
        (input.commercial_profit_try + input.kkeg_try - input.asgari_kv_exempt_deductions_try)
            .max(Decimal::ZERO),
    );
    let asgari_kv_try = round2(asgari_tax_base_try * ASGARI_KV_RATE);
    let asgari_kv_triggered = asgari_kv_try > calculated_regular_kv_try;
    let final_kv_payable_try = calculated_regular_kv_try.max(asgari_kv_try);

    CorporateTaxResult {
        regular_tax_base_try,
        export_tax_base_try,
        manufacturing_tax_base_try,
        general_tax_base_try,
        export_rate,
        manufacturing_rate,
        standard_rate,
        export_kv_try,
        manufacturing_kv_try,
        general_kv_try,
        calculated_regular_kv_try,
        asgari_tax_base_try,
        asgari_kv_try,
        asgari_kv_triggered,
        final_kv_payable_try,
    }
}
