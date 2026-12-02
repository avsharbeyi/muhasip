use std::collections::{HashMap, HashSet};

use muhasip_domain::CompanyAccount;
use muhasip_ledger::{verify_voucher_balance, JournalEntry, LedgerError};
use uuid::Uuid;

/// Severity level for a Phase 1 Pre-Flight validation issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreFlightSeverity {
    Error,
    Warning,
}

/// Single diagnostic issue emitted by the Pre-Flight validator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreFlightIssue {
    pub entry_id: Uuid,
    pub severity: PreFlightSeverity,
    pub code: String,
    pub message: String,
}

/// Aggregated result of running Pre-Flight validation across a batch of vouchers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreFlightReport {
    pub issues: Vec<PreFlightIssue>,
}

impl PreFlightReport {
    /// Returns `true` when the report contains zero `PreFlightSeverity::Error` issues.
    pub fn is_valid(&self) -> bool {
        !self
            .issues
            .iter()
            .any(|issue| issue.severity == PreFlightSeverity::Error)
    }
}

/// Phase 1 Pre-Flight validator enforcing intra-entry accounting invariants before export.
///
/// Phase 1 validates:
/// - Real and memo (`950`/`951`) TRY double-entry balance via `verify_voucher_balance`
/// - Non-empty entry and line descriptions
/// - Non-empty account codes that exist in `company_accounts`
/// - `1 Source Document = 1 Entry` when `is_edefter = true`
///
/// Cumulative account balance checks (e.g. negative Cash/Bank) are intentionally
/// deferred to Phase 2.
pub struct PreFlightValidator;

impl PreFlightValidator {
    pub fn validate_phase1(
        entries: &[JournalEntry],
        accounts: &[CompanyAccount],
        is_edefter: bool,
    ) -> PreFlightReport {
        let known_accounts: HashSet<&str> = accounts
            .iter()
            .map(|account| account.account_code.as_str())
            .collect();

        let mut issues = Vec::new();
        let mut seen_documents: HashMap<Uuid, Uuid> = HashMap::new();

        for entry in entries {
            // 1. Real & memo TRY double-entry balance check
            if let Err(err) = verify_voucher_balance(entry) {
                let code = match err {
                    LedgerError::EmptyVoucher => "EMPTY_VOUCHER",
                    LedgerError::UnbalancedRealLines { .. } => "UNBALANCED_REAL_LINES",
                    LedgerError::UnbalancedMemoLines { .. } => "UNBALANCED_MEMO_LINES",
                    LedgerError::NegativeOrBothSidesLine => "INVALID_LINE_AMOUNTS",
                    _ => "BALANCE_ERROR",
                };
                issues.push(PreFlightIssue {
                    entry_id: entry.id,
                    severity: PreFlightSeverity::Error,
                    code: code.to_string(),
                    message: err.to_string(),
                });
            }

            // 2. Entry-level description check
            if entry.description.trim().is_empty() {
                issues.push(PreFlightIssue {
                    entry_id: entry.id,
                    severity: PreFlightSeverity::Error,
                    code: "EMPTY_ENTRY_DESCRIPTION".to_string(),
                    message: "Journal entry description cannot be empty".to_string(),
                });
            }

            // 3. Line-level description, account code presence, and chart-of-accounts membership
            for (idx, line) in entry.lines.iter().enumerate() {
                if line.description.trim().is_empty() {
                    issues.push(PreFlightIssue {
                        entry_id: entry.id,
                        severity: PreFlightSeverity::Error,
                        code: "EMPTY_LINE_DESCRIPTION".to_string(),
                        message: format!("Journal line {} description cannot be empty", idx + 1),
                    });
                }

                if line.account_code.trim().is_empty() {
                    issues.push(PreFlightIssue {
                        entry_id: entry.id,
                        severity: PreFlightSeverity::Error,
                        code: "EMPTY_ACCOUNT_CODE".to_string(),
                        message: format!("Journal line {} account code cannot be empty", idx + 1),
                    });
                } else if !known_accounts.contains(line.account_code.as_str()) {
                    issues.push(PreFlightIssue {
                        entry_id: entry.id,
                        severity: PreFlightSeverity::Error,
                        code: "UNKNOWN_ACCOUNT_CODE".to_string(),
                        message: format!(
                            "Journal line {} uses unknown account code '{}'",
                            idx + 1,
                            line.account_code
                        ),
                    });
                }
            }

            // 4. e-Defter 1 Source Document = 1 Entry rule
            if is_edefter {
                if let Some(first_entry_id) = seen_documents.get(&entry.document_id) {
                    issues.push(PreFlightIssue {
                        entry_id: entry.id,
                        severity: PreFlightSeverity::Error,
                        code: "EDEFTER_DUPLICATE_DOCUMENT".to_string(),
                        message: format!(
                            "Document {} is already referenced by entry {} (e-Defter requires 1 source document = 1 entry)",
                            entry.document_id, first_entry_id
                        ),
                    });
                } else {
                    seen_documents.insert(entry.document_id, entry.id);
                }
            }
        }

        PreFlightReport { issues }
    }
}
