use muhasip_domain::{
    CompanyProfile, DocumentDirection, FleetType, KkegExpensePolicy, NormalizedDocument,
    NormalizedLine,
};
use muhasip_tax_params::TaxParameters;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{ExpensePolicy, MemoryStore, NaceRuleSet};

/// Fully classified invoice/receipt line ready for Turkish TDHP journal entry generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassifiedLine {
    pub line_no: u32,
    pub description: String,
    pub target_account: String,
    pub kkeg_account: Option<String>,
    pub expense_policy: ExpensePolicy,
    pub line_extension_amount: Decimal,
    pub vat_rate: Decimal,
    pub vat_amount: Decimal,
    pub tevkifat_ratio: Option<(u8, u8)>,
    pub tevkifat_amount: Decimal,
    pub vat2_pending_payment: bool,
    pub emit_memo_950_951: bool,
    pub deductible_ratio: Decimal,
    pub kkeg_ratio: Decimal,
    pub confidence: Decimal,
}

/// Prompt payload emitted when one or more document lines could not be deterministically classified.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiClassificationPrompt {
    pub document_id: Uuid,
    pub company_nace: String,
    pub direction: DocumentDirection,
    pub unmatched_lines: Vec<(u32, String, Decimal)>,
}

/// Output of `RuleEngine::classify`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleOutcome {
    Resolved(Vec<ClassifiedLine>),
    NeedsAiClassification(AiClassificationPrompt),
}

/// Deterministic Turkish accounting classification engine combining company memory,
/// NACE sector rules, and statutory Turkish tax policies.
#[derive(Debug, Clone)]
pub struct RuleEngine {
    nace_rules: NaceRuleSet,
}

impl RuleEngine {
    pub fn new(nace_rules: NaceRuleSet) -> Self {
        Self { nace_rules }
    }

    /// Classifies every line of `doc` using priority order:
    /// 1. Company Memory (`MemoryStore::lookup`)
    /// 2. NACE Sector Matrix (`NaceRuleSet::lookup`)
    /// 3. Fallback to `RuleOutcome::NeedsAiClassification` if any line is unmatched
    /// 4. Mandatory Turkish tax policies (passenger car 70/30, rent-a-car exemption, 7491 KDV-2)
    pub fn classify(
        &self,
        doc: &NormalizedDocument,
        company: &CompanyProfile,
        params: &TaxParameters,
        memory: &MemoryStore,
    ) -> RuleOutcome {
        let mut resolved = Vec::with_capacity(doc.lines.len());
        let mut unmatched_lines = Vec::new();

        for line in &doc.lines {
            let matched = doc
                .counterparty_vkn
                .as_deref()
                .and_then(|vkn| memory.lookup(doc.direction, vkn, &line.description))
                .map(|mem_rule| {
                    (
                        mem_rule.target_account.clone(),
                        mem_rule.expense_policy,
                        Decimal::ONE,
                    )
                })
                .or_else(|| {
                    self.nace_rules
                        .lookup(&company.primary_nace, doc.direction, &line.description)
                        .map(|nace_rule| {
                            (
                                nace_rule.target_account.clone(),
                                nace_rule.default_expense_policy,
                                Decimal::new(90, 2),
                            )
                        })
                })
                .or_else(|| {
                    if doc.direction == DocumentDirection::Sale {
                        Some((
                            "600".to_string(),
                            ExpensePolicy::FullDeductible,
                            Decimal::new(90, 2),
                        ))
                    } else {
                        None
                    }
                });

            match matched {
                Some((target_account, initial_policy, confidence)) => {
                    resolved.push(apply_tax_policies(
                        doc.direction,
                        line,
                        company,
                        params,
                        target_account,
                        initial_policy,
                        confidence,
                    ));
                }
                None => {
                    unmatched_lines.push((
                        line.line_no,
                        line.description.clone(),
                        line.line_extension_amount,
                    ));
                }
            }
        }

        if !unmatched_lines.is_empty() {
            return RuleOutcome::NeedsAiClassification(AiClassificationPrompt {
                document_id: doc.id,
                company_nace: company.primary_nace.clone(),
                direction: doc.direction,
                unmatched_lines,
            });
        }

        RuleOutcome::Resolved(resolved)
    }
}

fn kkeg_account_code(policy: KkegExpensePolicy) -> &'static str {
    match policy {
        KkegExpensePolicy::SubAccount770 => "770.99",
        KkegExpensePolicy::SubAccount689 => "689.01",
    }
}

fn apply_tax_policies(
    direction: DocumentDirection,
    line: &NormalizedLine,
    company: &CompanyProfile,
    params: &TaxParameters,
    target_account: String,
    initial_policy: ExpensePolicy,
    confidence: Decimal,
) -> ClassifiedLine {
    let force_passenger_car_7030 = initial_policy == ExpensePolicy::PassengerCar7030
        || (line.is_passenger_car_related
            && company.fleet_type == FleetType::PassengerOnly
            && initial_policy != ExpensePolicy::PassengerCarRentCap
            && initial_policy != ExpensePolicy::Kkeg100);

    let (expense_policy, deductible_ratio, kkeg_ratio, emit_memo_950_951, kkeg_account) =
        if force_passenger_car_7030 {
            if company.is_passenger_car_cap_exempt
                || (company.fleet_type == FleetType::CommercialOnly
                    && !line.is_passenger_car_related)
            {
                (
                    ExpensePolicy::FullDeductible,
                    Decimal::ONE,
                    Decimal::ZERO,
                    false,
                    None,
                )
            } else {
                (
                    ExpensePolicy::PassengerCar7030,
                    params.passenger_car_deductible_ratio,
                    params.passenger_car_kkeg_ratio,
                    true,
                    Some(kkeg_account_code(company.kkeg_policy).to_string()),
                )
            }
        } else {
            match initial_policy {
                ExpensePolicy::FullDeductible => (
                    ExpensePolicy::FullDeductible,
                    Decimal::ONE,
                    Decimal::ZERO,
                    false,
                    None,
                ),
                ExpensePolicy::PassengerCarRentCap => {
                    if company.is_passenger_car_cap_exempt {
                        (
                            ExpensePolicy::FullDeductible,
                            Decimal::ONE,
                            Decimal::ZERO,
                            false,
                            None,
                        )
                    } else if line.line_extension_amount > params.passenger_car_monthly_rent_cap_try
                        && line.line_extension_amount > Decimal::ZERO
                    {
                        let deductible = params.passenger_car_monthly_rent_cap_try
                            / line.line_extension_amount;
                        let kkeg = Decimal::ONE - deductible;
                        (
                            ExpensePolicy::PassengerCarRentCap,
                            deductible,
                            kkeg,
                            true,
                            Some(kkeg_account_code(company.kkeg_policy).to_string()),
                        )
                    } else {
                        (
                            ExpensePolicy::PassengerCarRentCap,
                            Decimal::ONE,
                            Decimal::ZERO,
                            false,
                            None,
                        )
                    }
                }
                ExpensePolicy::Kkeg100 => (
                    ExpensePolicy::Kkeg100,
                    Decimal::ZERO,
                    Decimal::ONE,
                    true,
                    Some(kkeg_account_code(company.kkeg_policy).to_string()),
                ),
                ExpensePolicy::PassengerCar7030 => unreachable!("handled by force_passenger_car_7030"),
            }
        };

    // 7491 Sayılı Kanun (01.01.2024+): Tevkifatlı purchases must route withheld KDV-2
    // to a payment-conditioned 191 sub-account rather than regular deductible 191.
    let vat2_pending_payment =
        direction == DocumentDirection::Purchase && line.tevkifat_amount > Decimal::ZERO;

    ClassifiedLine {
        line_no: line.line_no,
        description: line.description.clone(),
        target_account,
        kkeg_account,
        expense_policy,
        line_extension_amount: line.line_extension_amount,
        vat_rate: line.vat_rate,
        vat_amount: line.vat_amount,
        tevkifat_ratio: line.tevkifat_ratio,
        tevkifat_amount: line.tevkifat_amount,
        vat2_pending_payment,
        emit_memo_950_951,
        deductible_ratio,
        kkeg_ratio,
        confidence,
    }
}
