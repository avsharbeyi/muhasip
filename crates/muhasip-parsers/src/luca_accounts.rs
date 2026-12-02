use muhasip_domain::account::{AccountSource, CompanyAccount};

use crate::encoding::decode_turkish_text;
use crate::ParserError;

fn derive_root_code(account_code: &str, line_num: usize) -> Result<String, ParserError> {
    let root: String = account_code.chars().take(3).collect();
    if root.len() < 3 || !root.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParserError::InvalidCsv(format!(
            "line {line_num}: account code '{account_code}' must start with 3 digits"
        )));
    }
    Ok(root)
}

/// Parses a semicolon-delimited Luca account plan CSV (`KOD;AD;`).
///
/// Auto-detects UTF-8 (with or without BOM) and Turkish Windows-1254 (CP1254),
/// trims whitespace, skips empty lines and the `KOD;AD` header row, and derives
/// `root_code` from the first 3 digits of each account code.
pub fn parse_luca_account_plan_csv(bytes: &[u8]) -> Result<Vec<CompanyAccount>, ParserError> {
    let text = decode_turkish_text(bytes);
    let clean_text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);
    let mut accounts = Vec::new();

    for (idx, raw_line) in clean_text.lines().enumerate() {
        let line_num = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let mut parts = line.split(';');
        let account_code = parts
            .next()
            .ok_or_else(|| ParserError::InvalidCsv(format!("line {line_num}: missing columns")))?
            .trim();
        let name = parts
            .next()
            .ok_or_else(|| {
                ParserError::InvalidCsv(format!("line {line_num}: expected ';' delimiter"))
            })?
            .trim();

        if account_code.eq_ignore_ascii_case("KOD") && name.eq_ignore_ascii_case("AD") {
            continue;
        }

        if account_code.is_empty() || name.is_empty() {
            return Err(ParserError::InvalidCsv(format!(
                "line {line_num}: account code and name must be non-empty"
            )));
        }

        let root_code = derive_root_code(account_code, line_num)?;
        accounts.push(CompanyAccount {
            root_code,
            account_code: account_code.to_owned(),
            name: name.to_owned(),
            counterparty_vkn: None,
            source: AccountSource::LucaImport,
        });
    }

    Ok(accounts)
}
