use std::collections::HashSet;

use muhasip_domain::DocumentDirection;
use serde::{Deserialize, Serialize};

use crate::{turkish_lowercase, ExpensePolicy, RuleError};

/// Matching scope for a company-level classification memory rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MemoryMatchScope {
    VknAndItem,
    VknOnly,
}

/// Company-specific learned classification rule keyed by direction, counterparty VKN, and optional item pattern.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassificationMemoryRule {
    pub direction: DocumentDirection,
    pub counterparty_vkn: String,
    pub match_scope: MemoryMatchScope,
    pub item_pattern: Option<String>,
    pub target_account: String,
    pub expense_policy: ExpensePolicy,
}

/// In-memory store for company classification rules with mega-vendor VknOnly protection.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemoryStore {
    mega_vendor_vkns: HashSet<String>,
    rules: Vec<ClassificationMemoryRule>,
}

impl MemoryStore {
    /// Creates a new memory store with the given list of mega-vendor VKNs (fuel/retail/marketplace)
    /// that are forbidden from registering `MemoryMatchScope::VknOnly` rules.
    pub fn new(mega_vendor_vkns: Vec<String>) -> Self {
        let normalized = mega_vendor_vkns
            .into_iter()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .collect();
        Self {
            mega_vendor_vkns: normalized,
            rules: Vec::new(),
        }
    }

    /// Registers a company memory rule, rejecting `VknOnly` (or missing item patterns) for mega-vendors.
    pub fn register_rule(&mut self, rule: ClassificationMemoryRule) -> Result<(), RuleError> {
        let trimmed_vkn = rule.counterparty_vkn.trim();
        let is_mega_vendor = self.mega_vendor_vkns.contains(trimmed_vkn);

        if is_mega_vendor {
            let has_pattern = rule
                .item_pattern
                .as_deref()
                .is_some_and(|p| !p.trim().is_empty());
            if rule.match_scope == MemoryMatchScope::VknOnly || !has_pattern {
                return Err(RuleError::MegaVendorRequiresItemPattern(
                    rule.counterparty_vkn,
                ));
            }
        }

        self.rules.push(rule);
        Ok(())
    }

    /// Looks up the best matching rule for `(direction, vkn, item_desc)`.
    /// `VknAndItem` rules take precedence over `VknOnly` rules.
    pub fn lookup(
        &self,
        direction: DocumentDirection,
        vkn: &str,
        item_desc: &str,
    ) -> Option<&ClassificationMemoryRule> {
        let target_vkn = vkn.trim();
        let desc_lower = turkish_lowercase(item_desc);

        // First pass: more specific VknAndItem matches.
        for rule in &self.rules {
            if rule.direction != direction
                || rule.counterparty_vkn.trim() != target_vkn
                || rule.match_scope != MemoryMatchScope::VknAndItem
            {
                continue;
            }
            if let Some(pattern) = rule.item_pattern.as_deref() {
                let pat_lower = turkish_lowercase(pattern.trim());
                if !pat_lower.is_empty() && desc_lower.contains(&pat_lower) {
                    return Some(rule);
                }
            }
        }

        // Second pass: VknOnly matches.
        self.rules.iter().find(|rule| {
            rule.direction == direction
                && rule.counterparty_vkn.trim() == target_vkn
                && rule.match_scope == MemoryMatchScope::VknOnly
        })
    }
}
