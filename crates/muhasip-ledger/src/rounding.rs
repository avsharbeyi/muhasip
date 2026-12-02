use rust_decimal::{Decimal, RoundingStrategy};

/// Rounds a TRY monetary amount to 2 decimal places (kuruş) using
/// commercial rounding (`MidpointAwayFromZero`).
pub fn round2(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// Deterministically splits `total` by `ratio_a` into `(a, b)` at kuruş (`0.01 TRY`) precision.
///
/// `a` is rounded to 2 decimal places (`MidpointAwayFromZero`) and `b = total - a`
/// so that `a + b == total` holds identically without rounding drift.
pub fn split_ratio_try(total: Decimal, ratio_a: Decimal) -> (Decimal, Decimal) {
    let a = round2(total * ratio_a);
    let b = total - a;
    (a, b)
}
