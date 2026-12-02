use chrono::{Datelike, NaiveDate};
use muhasip_ledger::JournalEntry;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use rust_xlsxwriter::{Format, Workbook};
use serde::{Deserialize, Serialize};

use crate::ExportError;

const INDIRILECEK_KDV_HEADERS: [&str; 10] = [
    "SiraNo",
    "FaturaTarihi",
    "FaturaSeriSira",
    "SaticiUnvani",
    "SaticiVkn",
    "MalHizmetCinsi",
    "KdvHaricTutar",
    "KdvTutari",
    "ToplamTutar",
    "Donem",
];

const YUKLENILEN_KDV_HEADERS: [&str; 10] = [
    "SiraNo",
    "FaturaTarihi",
    "FaturaSeriSira",
    "SaticiUnvani",
    "SaticiVkn",
    "MalHizmetCinsi",
    "KdvHaricTutar",
    "FaturaKdvTutari",
    "YuklenilenKdvTutari",
    "Donem",
];

fn round2(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn to_excel_amount(value: Decimal, field: &str) -> Result<f64, ExportError> {
    // Convert Decimal -> f64 ONLY at the final rust_xlsxwriter cell boundary.
    round2(value)
        .to_f64()
        .ok_or_else(|| ExportError::XlsxWrite(format!("failed to convert {field} to f64")))
}

/// Single row of a GİB İndirilecek KDV Listesi (KDV İade).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndirilecekKdvRow {
    pub invoice_date: NaiveDate,
    pub invoice_no: String,
    pub seller_title: String,
    pub seller_vkn: String,
    pub item_description: String,
    pub net_amount_try: Decimal,
    pub vat_amount_try: Decimal,
    pub period: String,
}

/// Single row of a GİB Yüklenilen KDV Listesi (İhracat / Tam İstisna KDV İade).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YuklenilenKdvRow {
    pub invoice_date: NaiveDate,
    pub invoice_no: String,
    pub seller_title: String,
    pub seller_vkn: String,
    pub item_description: String,
    pub net_amount_try: Decimal,
    pub total_vat_try: Decimal,
    pub loaded_vat_try: Decimal,
    pub period: String,
}

/// Generated GİB Yüklenilen KDV `.xlsx` artifact along with statutory cap compliance metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YuklenilenKdvExport {
    pub filename: String,
    pub bytes: Vec<u8>,
    pub total_loaded_vat_try: Decimal,
    pub statutory_cap_try: Decimal,
    pub exceeds_statutory_cap: bool,
    pub excess_amount_try: Decimal,
    pub row_count: usize,
}

/// Exports GİB-format İndirilecek KDV Listesi as an `.xlsx` workbook.
pub fn export_indirilecek_kdv_xlsx(rows: &[IndirilecekKdvRow]) -> Result<Vec<u8>, ExportError> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet
        .set_name("IndirilecekKDV")
        .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;

    let header_format = Format::new().set_bold();
    let amount_format = Format::new().set_num_format("0.00");

    for (col, header) in INDIRILECEK_KDV_HEADERS.iter().enumerate() {
        worksheet
            .write_string_with_format(0, col as u16, *header, &header_format)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
    }

    for (idx, row) in rows.iter().enumerate() {
        let excel_row = (idx + 1) as u32;
        let sira_no = (idx + 1) as u32;
        let date_str = row.invoice_date.format("%d.%m.%Y").to_string();
        let net_try = round2(row.net_amount_try);
        let vat_try = round2(row.vat_amount_try);
        let total_try = round2(net_try + vat_try);

        worksheet
            .write_number(excel_row, 0, f64::from(sira_no))
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 1, &date_str)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 2, &row.invoice_no)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 3, &row.seller_title)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 4, &row.seller_vkn)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 5, &row.item_description)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_number_with_format(
                excel_row,
                6,
                to_excel_amount(net_try, "net_amount_try")?,
                &amount_format,
            )
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_number_with_format(
                excel_row,
                7,
                to_excel_amount(vat_try, "vat_amount_try")?,
                &amount_format,
            )
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_number_with_format(
                excel_row,
                8,
                to_excel_amount(total_try, "total_amount_try")?,
                &amount_format,
            )
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 9, &row.period)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
    }

    workbook
        .save_to_buffer()
        .map_err(|e| ExportError::XlsxWrite(e.to_string()))
}

/// Exports GİB-format Yüklenilen KDV Listesi as an `.xlsx` workbook and checks whether
/// `SUM(loaded_vat_try)` exceeds the statutory refund cap `round2(export_sales_try * max_vat_rate)`.
pub fn export_yuklenilen_kdv_xlsx(
    rows: &[YuklenilenKdvRow],
    export_sales_try: Decimal,
    max_vat_rate: Decimal,
) -> Result<YuklenilenKdvExport, ExportError> {
    let total_loaded_vat_try = round2(
        rows.iter()
            .fold(Decimal::ZERO, |acc, r| acc + r.loaded_vat_try),
    );
    let statutory_cap_try =
        round2(export_sales_try.max(Decimal::ZERO) * max_vat_rate.max(Decimal::ZERO));
    let exceeds_statutory_cap = total_loaded_vat_try > statutory_cap_try;
    let excess_amount_try = (total_loaded_vat_try - statutory_cap_try).max(Decimal::ZERO);

    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet
        .set_name("YuklenilenKDV")
        .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;

    let header_format = Format::new().set_bold();
    let amount_format = Format::new().set_num_format("0.00");

    for (col, header) in YUKLENILEN_KDV_HEADERS.iter().enumerate() {
        worksheet
            .write_string_with_format(0, col as u16, *header, &header_format)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
    }

    for (idx, row) in rows.iter().enumerate() {
        let excel_row = (idx + 1) as u32;
        let sira_no = (idx + 1) as u32;
        let date_str = row.invoice_date.format("%d.%m.%Y").to_string();

        worksheet
            .write_number(excel_row, 0, f64::from(sira_no))
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 1, &date_str)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 2, &row.invoice_no)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 3, &row.seller_title)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 4, &row.seller_vkn)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 5, &row.item_description)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_number_with_format(
                excel_row,
                6,
                to_excel_amount(row.net_amount_try, "net_amount_try")?,
                &amount_format,
            )
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_number_with_format(
                excel_row,
                7,
                to_excel_amount(row.total_vat_try, "total_vat_try")?,
                &amount_format,
            )
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_number_with_format(
                excel_row,
                8,
                to_excel_amount(row.loaded_vat_try, "loaded_vat_try")?,
                &amount_format,
            )
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        worksheet
            .write_string(excel_row, 9, &row.period)
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
    }

    let bytes = workbook
        .save_to_buffer()
        .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;

    Ok(YuklenilenKdvExport {
        filename: "yuklenilen_kdv_listesi.xlsx".to_string(),
        bytes,
        total_loaded_vat_try,
        statutory_cap_try,
        exceeds_statutory_cap,
        excess_amount_try,
        row_count: rows.len(),
    })
}

/// Extracts GİB İndirilecek KDV rows from TDHP journal vouchers.
///
/// Strictly enforces Law No. 7491 and TDHP memo isolation:
/// - Excludes `191.90` / `191.90.*` (payment-conditioned pending KDV-2).
/// - Excludes any line with `is_memo_account == true` or `950`/`951` memo account codes.
/// - Includes only positive deductible `191` / `191.*` debit lines.
pub fn extract_indirilecek_kdv_rows_from_vouchers(
    entries: &[JournalEntry],
) -> Vec<IndirilecekKdvRow> {
    let mut rows = Vec::new();

    for entry in entries {
        let regular_vat_lines: Vec<(&str, &str, Decimal)> = entry
            .lines
            .iter()
            .filter_map(|line| {
                let code = line.account_code.trim();
                if line.is_memo_account || is_memo_account_code(code) {
                    return None;
                }
                if !is_regular_deductible_vat_account(code) {
                    return None;
                }
                let net_vat = round2(line.debit_try - line.credit_try);
                if net_vat > Decimal::ZERO {
                    Some((code, line.description.as_str(), net_vat))
                } else {
                    None
                }
            })
            .collect();

        if regular_vat_lines.is_empty() {
            continue;
        }

        let non_vat_debit_sum = round2(
            entry
                .lines
                .iter()
                .filter(|line| {
                    let code = line.account_code.trim();
                    !line.is_memo_account
                        && !is_memo_account_code(code)
                        && !matches_account_prefix(code, "191")
                        && !matches_account_prefix(code, "391")
                        && line.debit_try > Decimal::ZERO
                })
                .fold(Decimal::ZERO, |acc, l| acc + l.debit_try),
        );

        let total_entry_vat: Decimal = regular_vat_lines
            .iter()
            .fold(Decimal::ZERO, |acc, (_, _, v)| acc + *v);

        let seller_title = entry
            .lines
            .iter()
            .find(|line| {
                let code = line.account_code.trim();
                !line.is_memo_account
                    && (matches_account_prefix(code, "320")
                        || matches_account_prefix(code, "329")
                        || matches_account_prefix(code, "336"))
                    && line.credit_try > Decimal::ZERO
                    && !line.description.trim().is_empty()
            })
            .map(|l| l.description.trim().to_string())
            .unwrap_or_else(|| entry.description.trim().to_string());

        let seller_vkn = extract_vkn_token(&seller_title)
            .or_else(|| extract_vkn_token(&entry.description))
            .unwrap_or_default();

        let period = format!(
            "{:04}-{:02}",
            entry.document_date.year(),
            entry.document_date.month()
        );
        let invoice_no = entry.document_id.to_string();

        for (code, line_desc, vat_amount_try) in &regular_vat_lines {
            let net_amount_try = if regular_vat_lines.len() == 1 && non_vat_debit_sum > Decimal::ZERO
            {
                non_vat_debit_sum
            } else if let Some(rate) = infer_vat_rate_from_account(code) {
                round2(*vat_amount_try / rate)
            } else if total_entry_vat > Decimal::ZERO && non_vat_debit_sum > Decimal::ZERO {
                round2(non_vat_debit_sum * (*vat_amount_try / total_entry_vat))
            } else {
                Decimal::ZERO
            };

            let item_description = if line_desc.trim().is_empty() {
                entry.description.trim().to_string()
            } else {
                line_desc.trim().to_string()
            };

            rows.push(IndirilecekKdvRow {
                invoice_date: entry.document_date,
                invoice_no: invoice_no.clone(),
                seller_title: seller_title.clone(),
                seller_vkn: seller_vkn.clone(),
                item_description,
                net_amount_try,
                vat_amount_try: *vat_amount_try,
                period: period.clone(),
            });
        }
    }

    rows
}

fn is_memo_account_code(code: &str) -> bool {
    matches_account_prefix(code, "950") || matches_account_prefix(code, "951")
}

fn is_pending_vat2_account(code: &str) -> bool {
    matches_account_prefix(code, "191.90")
}

fn is_regular_deductible_vat_account(code: &str) -> bool {
    matches_account_prefix(code, "191") && !is_pending_vat2_account(code)
}

fn matches_account_prefix(code: &str, prefix: &str) -> bool {
    code == prefix
        || code
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('.'))
}

fn infer_vat_rate_from_account(code: &str) -> Option<Decimal> {
    if matches_account_prefix(code, "191.20") {
        Some(Decimal::new(20, 2))
    } else if matches_account_prefix(code, "191.10") {
        Some(Decimal::new(10, 2))
    } else if matches_account_prefix(code, "191.01") {
        Some(Decimal::new(1, 2))
    } else if matches_account_prefix(code, "191.18") {
        Some(Decimal::new(18, 2))
    } else if matches_account_prefix(code, "191.08") {
        Some(Decimal::new(8, 2))
    } else {
        None
    }
}

fn extract_vkn_token(text: &str) -> Option<String> {
    text.split(|c: char| !c.is_ascii_digit())
        .find(|tok| tok.len() == 10 || tok.len() == 11)
        .map(ToString::to_string)
}
