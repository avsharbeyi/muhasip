use std::fs;
use std::path::Path;

use muhasip_domain::DocumentDirection;
use serde::{Deserialize, Serialize};

use crate::{turkish_lowercase, ExpensePolicy, RuleError};

/// Single NACE-scoped classification rule loaded from `nace_rules.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NaceRule {
    pub nace_prefix: String,
    pub item_keywords: Vec<String>,
    pub direction: DocumentDirection,
    pub target_account: String,
    pub default_expense_policy: ExpensePolicy,
}

#[derive(Debug, Deserialize)]
struct NaceRuleFile {
    #[serde(default)]
    rules: Vec<NaceRule>,
}

/// Collection of NACE sector rules supporting longest-prefix matching.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NaceRuleSet {
    rules: Vec<NaceRule>,
}

impl NaceRuleSet {
    /// Loads a NACE rule matrix from a TOML file on disk.
    pub fn load_from_file(path: &Path) -> Result<Self, RuleError> {
        let contents = fs::read_to_string(path)?;
        let parsed: NaceRuleFile =
            toml::from_str(&contents).map_err(|e| RuleError::Parse(e.to_string()))?;
        Ok(Self {
            rules: parsed.rules,
        })
    }

    /// Constructs a rule set directly from in-memory rules.
    pub fn from_rules(rules: Vec<NaceRule>) -> Self {
        Self { rules }
    }

    /// Looks up the most specific NACE rule matching `company_nace`, `direction`, and `item_desc`.
    /// Longest `nace_prefix` wins; ties preserve declaration order.
    pub fn lookup(
        &self,
        company_nace: &str,
        direction: DocumentDirection,
        item_desc: &str,
    ) -> Option<&NaceRule> {
        let normalized_nace = company_nace.trim();
        let desc_lower = turkish_lowercase(item_desc);

        let mut best: Option<(usize, &NaceRule)> = None;

        for rule in &self.rules {
            if rule.direction != direction {
                continue;
            }

            let prefix = rule.nace_prefix.trim();
            let (matches_nace, specificity) = if prefix.is_empty() || prefix == "*" {
                (true, 0)
            } else if normalized_nace.starts_with(prefix) {
                (true, prefix.len())
            } else {
                (false, 0)
            };

            if !matches_nace {
                continue;
            }

            let keyword_hit = rule.item_keywords.iter().any(|kw| {
                let kw_lower = turkish_lowercase(kw.trim());
                !kw_lower.is_empty() && desc_lower.contains(&kw_lower)
            });

            if !keyword_hit {
                continue;
            }

            match best {
                None => best = Some((specificity, rule)),
                Some((best_spec, _)) if specificity > best_spec => {
                    best = Some((specificity, rule));
                }
                _ => {}
            }
        }

        best.map(|(_, rule)| rule)
    }
}
