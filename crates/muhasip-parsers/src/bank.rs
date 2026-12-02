use std::io::Cursor;
use std::str::FromStr;

use calamine::{open_workbook_auto_from_rs, Data, Reader};
use chrono::NaiveDate;
pub use muhasip_domain::{BankTransaction, BankTxnDirection};
use rust_decimal::{Decimal, RoundingStrategy};

use crate::encoding::decode_turkish_text;
use crate::ParserError;

fn round2(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn parse_date_str(raw: &str) -> Result<NaiveDate, ParserError> {
    let s = raw.trim();
    let date_part = s
        .split(|c: char| c.is_whitespace() || c == 'T')
        .next()
        .unwrap_or(s);
    for fmt in ["%Y-%m-%d", "%d.%m.%Y", "%d/%m/%Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(date_part, fmt) {
            return Ok(d);
        }
    }
    Err(ParserError::InvalidCsv(format!("invalid bank date '{s}'")))
}

fn parse_decimal_str(raw: &str) -> Result<Decimal, ParserError> {
    let trimmed = raw
        .trim()
        .replace("TRY", "")
        .replace("TL", "")
        .replace('₺', "")
        .replace(' ', "");
    if trimmed.is_empty() {
        return Err(ParserError::InvalidCsv("empty amount".into()));
    }

    let normalized = match (trimmed.rfind(','), trimmed.rfind('.')) {
        (Some(comma_pos), Some(dot_pos)) => {
            if comma_pos > dot_pos {
                // Turkish format: 12.450,75 -> 12450.75
                trimmed.replace('.', "").replace(',', ".")
            } else {
                // US/international format: 12,450.75 -> 12450.75
                trimmed.replace(',', "")
            }
        }
        (Some(_), None) => {
            // Decimal comma: 24,50 -> 24.50
            trimmed.replace(',', ".")
        }
        (None, Some(_)) | (None, None) => trimmed,
    };

    Decimal::from_str(&normalized)
        .map(round2)
        .map_err(|_| ParserError::InvalidCsv(format!("invalid amount '{raw}'")))
}

fn parse_direction_str(raw: &str) -> Result<Option<BankTxnDirection>, ParserError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let norm: String = trimmed
        .chars()
        .filter(|c| *c != '\u{307}')
        .map(|c| match c {
            'İ' | 'I' | 'ı' | 'i' => 'i',
            'Ü' | 'ü' => 'u',
            'Ö' | 'ö' => 'o',
            'Ş' | 'ş' => 's',
            'Ç' | 'ç' => 'c',
            'Ğ' | 'ğ' => 'g',
            other => other.to_ascii_lowercase(),
        })
        .collect();

    match norm.as_str() {
        "c" | "cr" | "credit" | "alacak" | "a" | "giris" | "inflow" | "+" => {
            Ok(Some(BankTxnDirection::Inflow))
        }
        "d" | "dr" | "debit" | "borc" | "b" | "cikis" | "outflow" | "-" => {
            Ok(Some(BankTxnDirection::Outflow))
        }
        _ => Err(ParserError::InvalidCsv(format!(
            "unrecognized bank direction '{trimmed}'"
        ))),
    }
}

fn resolve_amount_and_direction(
    signed_amount: Decimal,
    explicit_dir: Option<BankTxnDirection>,
) -> Result<(Decimal, BankTxnDirection), ParserError> {
    if signed_amount.is_zero() {
        return Err(ParserError::InvalidCsv(
            "bank transaction amount cannot be zero".into(),
        ));
    }

    let direction = match explicit_dir {
        Some(dir) => dir,
        None if signed_amount.is_sign_negative() => BankTxnDirection::Outflow,
        None => BankTxnDirection::Inflow,
    };

    Ok((round2(signed_amount.abs()), direction))
}

fn is_header_cell(cell: &str) -> bool {
    let norm: String = cell
        .trim()
        .chars()
        .filter(|c| *c != '\u{307}')
        .map(|c| match c {
            'İ' | 'I' | 'ı' | 'i' => 'i',
            other => other.to_ascii_lowercase(),
        })
        .collect();
    matches!(norm.as_str(), "tarih" | "date" | "valortarihi" | "valor")
}

fn opt_non_empty(s: Option<&str>) -> Option<String> {
    s.map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

/// Parses a Turkish or UTF-8 bank statement CSV (`;` or `,` delimited).
///
/// Expected columns: `Tarih;Aciklama;Tutar[;Yon[;Vkn[;Referans]]]`.
/// If `Yon` is empty or omitted, negative `Tutar` maps to `Outflow` and positive to `Inflow`.
pub fn parse_bank_statement_csv(bytes: &[u8]) -> Result<Vec<BankTransaction>, ParserError> {
    let text = decode_turkish_text(bytes);
    let clean_text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);

    let first_non_empty = clean_text.lines().map(str::trim).find(|l| !l.is_empty());
    let Some(first_line) = first_non_empty else {
        return Ok(Vec::new());
    };
    let delimiter = if first_line.contains(';') { ';' } else { ',' };

    let mut txns = Vec::new();
    for (idx, raw_line) in clean_text.lines().enumerate() {
        let line_num = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let cols: Vec<&str> = line.split(delimiter).collect();
        if cols.len() < 3 {
            return Err(ParserError::InvalidCsv(format!(
                "line {line_num}: expected at least 3 columns (Tarih, Aciklama, Tutar)"
            )));
        }

        if is_header_cell(cols[0]) {
            continue;
        }

        let txn_date = parse_date_str(cols[0])?;
        let description = cols[1].trim().to_owned();
        if description.is_empty() {
            return Err(ParserError::InvalidCsv(format!(
                "line {line_num}: description must be non-empty"
            )));
        }

        let signed_amount = parse_decimal_str(cols[2])?;
        let explicit_dir = match cols.get(3) {
            Some(v) => parse_direction_str(v)?,
            None => None,
        };
        let (amount_try, direction) = resolve_amount_and_direction(signed_amount, explicit_dir)?;
        let counterparty_vkn = opt_non_empty(cols.get(4).copied());
        let reference = opt_non_empty(cols.get(5).copied());

        txns.push(BankTransaction {
            txn_date,
            description,
            amount_try,
            direction,
            counterparty_vkn,
            reference,
        });
    }

    Ok(txns)
}

fn extract_vkn_from_narrative(narrative: &str) -> Option<String> {
    let upper = narrative.to_ascii_uppercase();
    let idx = upper.find("VKN")?;
    let after = &narrative[idx + 3..];
    let digits: String = after
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.len() == 10 || digits.len() == 11 {
        Some(digits)
    } else {
        None
    }
}

fn parse_mt940_61_line(body: &str) -> Result<BankTransaction, ParserError> {
    let s = body.trim();
    if s.len() < 9 || !s.is_ascii() {
        return Err(ParserError::InvalidCsv(format!(
            "MT940 :61: line too short or non-ASCII: '{s}'"
        )));
    }

    let yy: i32 = s[0..2]
        .parse()
        .map_err(|_| ParserError::InvalidCsv(format!("MT940 invalid year in ':61:{s}'")))?;
    let mm: u32 = s[2..4]
        .parse()
        .map_err(|_| ParserError::InvalidCsv(format!("MT940 invalid month in ':61:{s}'")))?;
    let dd: u32 = s[4..6]
        .parse()
        .map_err(|_| ParserError::InvalidCsv(format!("MT940 invalid day in ':61:{s}'")))?;
    let txn_date = NaiveDate::from_ymd_opt(2000 + yy, mm, dd)
        .ok_or_else(|| ParserError::InvalidCsv(format!("MT940 invalid date in ':61:{s}'")))?;

    let mut rest = &s[6..];
    // Optional 4-digit entry date (MMDD)
    if rest.len() >= 4 && rest.as_bytes()[..4].iter().all(|b| b.is_ascii_digit()) {
        rest = &rest[4..];
    }

    // Credit/Debit mark: RC, RD, C, D
    let (direction, after_cd) = if let Some(r) = rest.strip_prefix("RC") {
        (BankTxnDirection::Outflow, r)
    } else if let Some(r) = rest.strip_prefix("RD") {
        (BankTxnDirection::Inflow, r)
    } else if let Some(r) = rest.strip_prefix('C') {
        (BankTxnDirection::Inflow, r)
    } else if let Some(r) = rest.strip_prefix('D') {
        (BankTxnDirection::Outflow, r)
    } else {
        return Err(ParserError::InvalidCsv(format!(
            "MT940 missing C/D mark in ':61:{s}'"
        )));
    };

    // Optional 1-char funds code (alphabetic)
    let mut after_funds = after_cd;
    if let Some(first) = after_funds.chars().next() {
        if first.is_ascii_alphabetic() {
            after_funds = &after_funds[first.len_utf8()..];
        }
    }

    // Amount digits with ',' or '.'
    let amount_len = after_funds
        .bytes()
        .take_while(|b| b.is_ascii_digit() || *b == b',' || *b == b'.')
        .count();
    if amount_len == 0 {
        return Err(ParserError::InvalidCsv(format!(
            "MT940 missing amount in ':61:{s}'"
        )));
    }
    let amount_raw = &after_funds[..amount_len];
    let amount_try = parse_decimal_str(amount_raw)?.abs();
    if amount_try.is_zero() {
        return Err(ParserError::InvalidCsv(format!(
            "MT940 zero amount in ':61:{s}'"
        )));
    }

    let reference = opt_non_empty(Some(&after_funds[amount_len..]));

    Ok(BankTransaction {
        txn_date,
        description: String::new(),
        amount_try,
        direction,
        counterparty_vkn: None,
        reference,
    })
}

/// Parses a SWIFT MT940 bank statement (`:61:` statement lines + `:86:` narrative lines).
pub fn parse_bank_statement_mt940(bytes: &[u8]) -> Result<Vec<BankTransaction>, ParserError> {
    let text = decode_turkish_text(bytes);
    let clean_text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);

    let mut txns: Vec<BankTransaction> = Vec::new();
    let mut in_narrative = false;

    for raw_line in clean_text.lines() {
        let line = raw_line.trim_end_matches('\r').trim();
        if line.is_empty() {
            continue;
        }

        if let Some(body) = line.strip_prefix(":61:") {
            in_narrative = false;
            txns.push(parse_mt940_61_line(body)?);
        } else if let Some(body) = line.strip_prefix(":86:") {
            in_narrative = true;
            if let Some(last) = txns.last_mut() {
                let text_part = body.trim();
                if !text_part.is_empty() {
                    if !last.description.is_empty() {
                        last.description.push(' ');
                    }
                    last.description.push_str(text_part);
                }
            }
        } else if line.starts_with(':') {
            in_narrative = false;
        } else if in_narrative {
            if let Some(last) = txns.last_mut() {
                if !last.description.is_empty() {
                    last.description.push(' ');
                }
                last.description.push_str(line);
            }
        }
    }

    if txns.is_empty() {
        return Err(ParserError::InvalidCsv(
            "no MT940 :61: transactions found".into(),
        ));
    }

    for txn in &mut txns {
        if txn.counterparty_vkn.is_none() {
            txn.counterparty_vkn = extract_vkn_from_narrative(&txn.description);
        }
        if txn.description.is_empty() {
            txn.description = txn
                .reference
                .clone()
                .unwrap_or_else(|| "MT940 Banka Hareketi".to_owned());
        }
    }

    Ok(txns)
}

fn cell_to_string(cell: Option<&Data>) -> String {
    match cell {
        Some(Data::String(s)) => s.trim().to_owned(),
        Some(Data::Int(v)) => v.to_string(),
        Some(Data::Float(v)) => {
            Decimal::try_from(*v)
                .map(|d| d.normalize().to_string())
                .unwrap_or_default()
        }
        Some(Data::DateTimeIso(s)) => s.trim().to_owned(),
        Some(Data::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn cell_to_date(cell: Option<&Data>) -> Result<NaiveDate, ParserError> {
    match cell {
        Some(Data::DateTime(dt)) => {
            let serial_dec = Decimal::try_from(dt.as_f64())
                .map_err(|_| ParserError::InvalidCsv("invalid Excel datetime serial".into()))?;
            let days = serial_dec
                .trunc()
                .to_string()
                .parse::<i64>()
                .map_err(|_| ParserError::InvalidCsv("invalid Excel datetime days".into()))?;
            let epoch = NaiveDate::from_ymd_opt(1899, 12, 30)
                .ok_or_else(|| ParserError::InvalidCsv("invalid Excel epoch".into()))?;
            epoch
                .checked_add_signed(chrono::Duration::days(days))
                .ok_or_else(|| ParserError::InvalidCsv("Excel date out of range".into()))
        }
        Some(Data::DateTimeIso(s)) | Some(Data::String(s)) => parse_date_str(s),
        _ => Err(ParserError::InvalidCsv(
            "missing or invalid date cell in Excel bank statement".into(),
        )),
    }
}

/// Converts a `calamine::Data` cell directly to `Decimal` rounded to 2dp at the Excel boundary.
/// Zero floating-point arithmetic is performed.
fn cell_to_decimal(cell: Option<&Data>) -> Result<Decimal, ParserError> {
    match cell {
        Some(Data::Float(v)) => Decimal::try_from(*v)
            .map(round2)
            .map_err(|_| ParserError::InvalidCsv(format!("non-finite Excel float: {v}"))),
        Some(Data::Int(v)) => Ok(Decimal::from(*v)),
        Some(Data::String(s)) => parse_decimal_str(s),
        _ => Err(ParserError::InvalidCsv(
            "missing or invalid amount cell in Excel bank statement".into(),
        )),
    }
}

fn normalize_tr_header(cell: &str) -> String {
    cell.trim()
        .chars()
        .filter(|c| *c != '\u{307}')
        .map(|c| match c {
            'İ' | 'I' | 'ı' | 'i' => 'i',
            'Ü' | 'ü' => 'u',
            'Ö' | 'ö' => 'o',
            'Ş' | 'ş' => 's',
            'Ç' | 'ç' => 'c',
            'Ğ' | 'ğ' => 'g',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

struct ExcelColumnMap {
    header_row_idx: usize,
    date_col: usize,
    desc_col: usize,
    fallback_desc_col: Option<usize>,
    amount_col: Option<usize>,
    debit_col: Option<usize>,
    credit_col: Option<usize>,
    dir_col: Option<usize>,
    vkn_col: Option<usize>,
    ref_col: Option<usize>,
}

fn detect_turkish_bank_header(rows: &[Vec<Data>]) -> Option<ExcelColumnMap> {
    for (row_idx, row) in rows.iter().enumerate().take(40) {
        let norms: Vec<String> = row.iter().map(|c| normalize_tr_header(&cell_to_string(Some(c)))).collect();
        let date_col = norms
            .iter()
            .position(|h| h == "islem tarihi" || h == "tarih" || h == "date")
            .or_else(|| norms.iter().position(|h| h.contains("tarih") && !h.contains("aralig") && !h.contains("saat")));
        let amount_col = norms
            .iter()
            .position(|h| h == "tutar" || h == "islem tutari" || h == "miktar" || h == "amount");
        let debit_col = norms.iter().position(|h| h == "borc" || h == "cikis" || h == "debit");
        let credit_col = norms.iter().position(|h| h == "alacak" || h == "giris" || h == "credit");
        let desc_col = norms
            .iter()
            .position(|h| h == "aciklama" || h == "islem aciklamasi" || h == "description")
            .or_else(|| norms.iter().position(|h| h.contains("aciklama")));

        let Some(date_col) = date_col else {
            continue;
        };
        if amount_col.is_none() && (debit_col.is_none() || credit_col.is_none()) {
            continue;
        }
        let Some(desc_col) = desc_col else {
            continue;
        };
        // Avoid matching the simple 3-column synthetic header on row 0 unless it actually has >= 4 bank columns
        if row_idx == 0 && row.len() <= 6 && date_col == 0 && desc_col == 1 && amount_col == Some(2) {
            return None;
        }

        let fallback_desc_col = norms.iter().position(|h| h == "islem" || h == "islem tipi" || h == "islem turu");
        let dir_col = norms.iter().position(|h| h == "b/a" || h == "yon" || h == "borc/alacak" || h == "islem yonu");
        let vkn_col = norms.iter().position(|h| h == "vkn" || h == "tckn/vkn" || h == "vergi no");
        let ref_col = norms.iter().position(|h| h == "islem no" || h == "referans" || h == "ref no" || h == "fis no");

        return Some(ExcelColumnMap {
            header_row_idx: row_idx,
            date_col,
            desc_col,
            fallback_desc_col,
            amount_col,
            debit_col,
            credit_col,
            dir_col,
            vkn_col,
            ref_col,
        });
    }
    None
}

/// Parses an Excel (`.xls` BIFF8 or `.xlsx`) bank statement via `calamine`.
///
/// Automatically detects real Turkish bank statement headers (VakıfBank, Garanti, İş Bankası,
/// Ziraat, Akbank, Yapı Kredi, TEB, etc.) with leading metadata rows, or falls back to
/// positional columns `Tarih | Aciklama | Tutar [| Yon [| Vkn [| Referans]]]`.
pub fn parse_bank_statement_excel(bytes: &[u8]) -> Result<Vec<BankTransaction>, ParserError> {
    let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes))
        .map_err(|e| ParserError::InvalidCsv(format!("failed to open Excel workbook: {e}")))?;

    let first_sheet = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| ParserError::InvalidCsv("Excel workbook contains no worksheets".into()))?;

    let range = workbook
        .worksheet_range(&first_sheet)
        .map_err(|e| ParserError::InvalidCsv(format!("failed to read Excel sheet: {e}")))?;

    let all_rows: Vec<Vec<Data>> = range.rows().map(|r| r.to_vec()).collect();

    if let Some(col_map) = detect_turkish_bank_header(&all_rows) {
        let mut txns = Vec::new();
        for row in all_rows.iter().skip(col_map.header_row_idx + 1) {
            if row.iter().all(|c| matches!(c, Data::Empty)) {
                continue;
            }
            let Ok(txn_date) = cell_to_date(row.get(col_map.date_col)) else {
                // Skip footer/summary rows that don't carry a valid transaction date.
                continue;
            };

            let mut description = cell_to_string(row.get(col_map.desc_col));
            if description.is_empty() {
                if let Some(fb) = col_map.fallback_desc_col {
                    description = cell_to_string(row.get(fb));
                }
            }
            if description.is_empty() {
                description = "Banka Hareketi".to_owned();
            }

            let (amount_try, direction) = if let Some(amt_col) = col_map.amount_col {
                let Ok(signed_amount) = cell_to_decimal(row.get(amt_col)) else {
                    continue;
                };
                if signed_amount.is_zero() {
                    continue;
                }
                let explicit_dir = col_map
                    .dir_col
                    .and_then(|c| parse_direction_str(&cell_to_string(row.get(c))).ok())
                    .flatten();
                resolve_amount_and_direction(signed_amount, explicit_dir)?
            } else {
                let debit = col_map
                    .debit_col
                    .and_then(|c| cell_to_decimal(row.get(c)).ok())
                    .unwrap_or(Decimal::ZERO)
                    .abs();
                let credit = col_map
                    .credit_col
                    .and_then(|c| cell_to_decimal(row.get(c)).ok())
                    .unwrap_or(Decimal::ZERO)
                    .abs();
                if credit > Decimal::ZERO {
                    (round2(credit), BankTxnDirection::Inflow)
                } else if debit > Decimal::ZERO {
                    (round2(debit), BankTxnDirection::Outflow)
                } else {
                    continue;
                }
            };

            let counterparty_vkn = col_map
                .vkn_col
                .and_then(|c| opt_non_empty(Some(&cell_to_string(row.get(c)))))
                .or_else(|| extract_vkn_from_narrative(&description));
            let reference = col_map
                .ref_col
                .and_then(|c| opt_non_empty(Some(&cell_to_string(row.get(c)))));

            txns.push(BankTransaction {
                txn_date,
                description,
                amount_try,
                direction,
                counterparty_vkn,
                reference,
            });
        }
        return Ok(txns);
    }

    let mut txns = Vec::new();
    for (row_idx, row) in all_rows.iter().enumerate() {
        let row_num = row_idx + 1;
        if row.iter().all(|c| matches!(c, Data::Empty)) {
            continue;
        }
        if row.len() < 3 {
            return Err(ParserError::InvalidCsv(format!(
                "row {row_num}: expected at least 3 columns (Tarih, Aciklama, Tutar)"
            )));
        }

        let first_str = cell_to_string(row.first());
        if is_header_cell(&first_str) {
            continue;
        }

        let txn_date = cell_to_date(row.first())?;
        let description = cell_to_string(row.get(1));
        if description.is_empty() {
            return Err(ParserError::InvalidCsv(format!(
                "row {row_num}: description must be non-empty"
            )));
        }

        let signed_amount = cell_to_decimal(row.get(2))?;
        let dir_str = cell_to_string(row.get(3));
        let explicit_dir = parse_direction_str(&dir_str)?;
        let (amount_try, direction) = resolve_amount_and_direction(signed_amount, explicit_dir)?;

        let vkn_str = cell_to_string(row.get(4));
        let counterparty_vkn = opt_non_empty(Some(&vkn_str));
        let ref_str = cell_to_string(row.get(5));
        let reference = opt_non_empty(Some(&ref_str));

        txns.push(BankTransaction {
            txn_date,
            description,
            amount_try,
            direction,
            counterparty_vkn,
            reference,
        });
    }

    Ok(txns)
}
