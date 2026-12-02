use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use thiserror::Error;

/// Errors returned while loading, validating, or resolving tax parameter snapshots.
#[derive(Debug, Error)]
pub enum TaxParamError {
    #[error("I/O error loading tax parameters: {0}")]
    Io(#[from] std::io::Error),

    #[error("TOML parse error in tax parameters: {0}")]
    Parse(#[from] toml::de::Error),

    #[error("no tax parameter snapshot effective on or before {0}")]
    NoSnapshotForDate(NaiveDate),

    #[error("tax parameter registry cannot be empty")]
    EmptyRegistry,

    #[error("invalid tax parameter: {0}")]
    InvalidParameter(String),
}

/// Date-versioned Turkish tax rates and statutory caps for a single effective period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxParameters {
    pub effective_from: NaiveDate,
    pub vat_rates: Vec<Decimal>,
    pub passenger_car_deductible_ratio: Decimal,
    pub passenger_car_kkeg_ratio: Decimal,
    pub passenger_car_monthly_rent_cap_try: Decimal,
    pub passenger_car_otv_kdv_expense_cap_try: Decimal,
    pub passenger_car_depr_cap_excl_tax_try: Decimal,
    pub passenger_car_depr_cap_incl_tax_try: Decimal,
    pub fixed_asset_direct_expense_limit_try: Decimal,
    pub rent_withholding_rate: Decimal,
    pub smm_withholding_rate: Decimal,
}

impl TaxParameters {
    /// Validates internal invariants for a single tax parameter snapshot.
    pub fn validate(&self) -> Result<(), TaxParamError> {
        if self.vat_rates.is_empty() {
            return Err(TaxParamError::InvalidParameter(
                "vat_rates cannot be empty".to_string(),
            ));
        }

        for rate in &self.vat_rates {
            validate_ratio(*rate, "vat_rate")?;
        }

        validate_ratio(
            self.passenger_car_deductible_ratio,
            "passenger_car_deductible_ratio",
        )?;
        validate_ratio(self.passenger_car_kkeg_ratio, "passenger_car_kkeg_ratio")?;

        let car_ratio_sum = self.passenger_car_deductible_ratio + self.passenger_car_kkeg_ratio;
        if car_ratio_sum != Decimal::ONE {
            return Err(TaxParamError::InvalidParameter(format!(
                "passenger_car_deductible_ratio ({}) + passenger_car_kkeg_ratio ({}) must equal 1, got {}",
                self.passenger_car_deductible_ratio, self.passenger_car_kkeg_ratio, car_ratio_sum
            )));
        }

        validate_non_negative(
            self.passenger_car_monthly_rent_cap_try,
            "passenger_car_monthly_rent_cap_try",
        )?;
        validate_non_negative(
            self.passenger_car_otv_kdv_expense_cap_try,
            "passenger_car_otv_kdv_expense_cap_try",
        )?;
        validate_non_negative(
            self.passenger_car_depr_cap_excl_tax_try,
            "passenger_car_depr_cap_excl_tax_try",
        )?;
        validate_non_negative(
            self.passenger_car_depr_cap_incl_tax_try,
            "passenger_car_depr_cap_incl_tax_try",
        )?;
        if self.passenger_car_depr_cap_incl_tax_try < self.passenger_car_depr_cap_excl_tax_try {
            return Err(TaxParamError::InvalidParameter(
                "passenger_car_depr_cap_incl_tax_try cannot be less than passenger_car_depr_cap_excl_tax_try"
                    .to_string(),
            ));
        }
        validate_non_negative(
            self.fixed_asset_direct_expense_limit_try,
            "fixed_asset_direct_expense_limit_try",
        )?;

        validate_ratio(self.rent_withholding_rate, "rent_withholding_rate")?;
        validate_ratio(self.smm_withholding_rate, "smm_withholding_rate")?;

        Ok(())
    }
}

fn validate_ratio(value: Decimal, field: &str) -> Result<(), TaxParamError> {
    if value < Decimal::ZERO || value > Decimal::ONE {
        return Err(TaxParamError::InvalidParameter(format!(
            "{field} must be between 0 and 1, got {value}"
        )));
    }
    Ok(())
}

fn validate_non_negative(value: Decimal, field: &str) -> Result<(), TaxParamError> {
    if value < Decimal::ZERO {
        return Err(TaxParamError::InvalidParameter(format!(
            "{field} must be non-negative, got {value}"
        )));
    }
    Ok(())
}

/// Registry of date-versioned Turkish tax parameter snapshots sorted by `effective_from`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxParamRegistry {
    snapshots: Vec<TaxParameters>,
}

impl TaxParamRegistry {
    /// Loads and validates all `effective_*.toml` tax parameter snapshots from `path`.
    pub fn load_from_dir(path: &Path) -> Result<Self, TaxParamError> {
        let mut toml_paths = Vec::new();
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let entry_path = entry.path();
            let file_name = entry_path.file_name().and_then(|n| n.to_str());
            if entry_path.is_file()
                && entry_path.extension().and_then(|ext| ext.to_str()) == Some("toml")
                && file_name.is_some_and(|n| n.starts_with("effective_"))
            {
                toml_paths.push(entry_path);
            }
        }
        toml_paths.sort();

        let mut snapshots = Vec::with_capacity(toml_paths.len());
        for file_path in toml_paths {
            let contents = fs::read_to_string(&file_path)?;
            let params: TaxParameters = toml::from_str(&contents)?;
            snapshots.push(params);
        }

        Self::from_snapshots(snapshots)
    }

    /// Builds a validated registry from an arbitrary list of snapshots.
    pub fn from_snapshots(mut snapshots: Vec<TaxParameters>) -> Result<Self, TaxParamError> {
        if snapshots.is_empty() {
            return Err(TaxParamError::EmptyRegistry);
        }

        for snapshot in &snapshots {
            snapshot.validate()?;
        }

        snapshots.sort_by_key(|s| s.effective_from);

        for pair in snapshots.windows(2) {
            if pair[0].effective_from == pair[1].effective_from {
                return Err(TaxParamError::InvalidParameter(format!(
                    "duplicate effective_from date: {}",
                    pair[0].effective_from
                )));
            }
        }

        Ok(Self { snapshots })
    }

    /// Resolves the snapshot with the greatest `effective_from <= doc_date`.
    pub fn resolve_for_date(&self, doc_date: NaiveDate) -> Result<&TaxParameters, TaxParamError> {
        let idx = self
            .snapshots
            .partition_point(|s| s.effective_from <= doc_date);
        if idx == 0 {
            return Err(TaxParamError::NoSnapshotForDate(doc_date));
        }
        Ok(&self.snapshots[idx - 1])
    }
}
