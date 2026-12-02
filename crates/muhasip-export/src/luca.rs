use std::collections::HashMap;

use encoding_rs::WINDOWS_1254;
use muhasip_ledger::JournalEntry;
use rust_decimal::prelude::ToPrimitive;
use rust_xlsxwriter::{Format, Workbook};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ExportError;

const LUCA_HEADERS: [&str; 8] = [
    "FisNo",
    "Tarih",
    "BelgeTarihi",
    "HesapKodu",
    "Aciklama",
    "Borc",
    "Alacak",
    "Nazim",
];

/// Reference to a journal entry version that has been exported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedEntryRef {
    pub journal_entry_id: Uuid,
    pub entry_version: u32,
}

/// Non-fatal warning emitted during export (e.g., re-exporting a modified entry).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportWarning {
    pub journal_entry_id: Uuid,
    pub code: String,
    pub message: String,
}

/// Output artifact produced by an `ExportAdapter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportOutput {
    pub filename: String,
    pub bytes: Vec<u8>,
    pub exported_entries: Vec<ExportedEntryRef>,
    pub warnings: Vec<ExportWarning>,
}

/// Adapter trait for exporting journal vouchers to external accounting software.
pub trait ExportAdapter {
    fn export(
        &self,
        entries: &[JournalEntry],
        prev_exported: &[ExportedEntryRef],
    ) -> Result<ExportOutput, ExportError>;
}

/// Delta-only exporter for Turkish Luca accounting software (XLSX and CP1254 CSV).
#[derive(Debug, Default, Clone, Copy)]
pub struct LucaExportAdapter;

impl ExportAdapter for LucaExportAdapter {
    fn export(
        &self,
        entries: &[JournalEntry],
        prev_exported: &[ExportedEntryRef],
    ) -> Result<ExportOutput, ExportError> {
        self.export_xlsx(entries, prev_exported)
    }
}

impl LucaExportAdapter {
    /// Exports new and modified journal entries as a Luca-compatible `.xlsx` workbook.
    pub fn export_xlsx(
        &self,
        entries: &[JournalEntry],
        prev_exported: &[ExportedEntryRef],
    ) -> Result<ExportOutput, ExportError> {
        let (selected, exported_entries, warnings) = select_delta_entries(entries, prev_exported)?;

        let mut workbook = Workbook::new();
        let worksheet = workbook.add_worksheet();
        worksheet
            .set_name("LucaFis")
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;

        let header_format = Format::new().set_bold();
        let amount_format = Format::new().set_num_format("0.00");

        for (col, header) in LUCA_HEADERS.iter().enumerate() {
            worksheet
                .write_string_with_format(0, col as u16, *header, &header_format)
                .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
        }

        let mut row: u32 = 1;
        for (fis_idx, entry) in selected.iter().enumerate() {
            let fis_no = (fis_idx + 1) as u32;
            let tarih = entry.posting_date.format("%d.%m.%Y").to_string();
            let belge_tarihi = entry.document_date.format("%d.%m.%Y").to_string();

            for line in &entry.lines {
                let aciklama = if line.description.trim().is_empty() {
                    entry.description.as_str()
                } else {
                    line.description.as_str()
                };

                // Convert Decimal -> f64 ONLY at the final Excel cell serialization boundary.
                // Zero floating-point arithmetic is performed.
                let borc = line
                    .debit_try
                    .round_dp(2)
                    .to_f64()
                    .ok_or_else(|| ExportError::XlsxWrite("failed to convert debit_try to f64".to_string()))?;
                let alacak = line
                    .credit_try
                    .round_dp(2)
                    .to_f64()
                    .ok_or_else(|| ExportError::XlsxWrite("failed to convert credit_try to f64".to_string()))?;
                let nazim = if line.is_memo_account { "E" } else { "H" };

                worksheet
                    .write_number(row, 0, f64::from(fis_no))
                    .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
                worksheet
                    .write_string(row, 1, &tarih)
                    .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
                worksheet
                    .write_string(row, 2, &belge_tarihi)
                    .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
                worksheet
                    .write_string(row, 3, &line.account_code)
                    .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
                worksheet
                    .write_string(row, 4, aciklama)
                    .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
                worksheet
                    .write_number_with_format(row, 5, borc, &amount_format)
                    .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
                worksheet
                    .write_number_with_format(row, 6, alacak, &amount_format)
                    .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;
                worksheet
                    .write_string(row, 7, nazim)
                    .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;

                row += 1;
            }
        }

        let bytes = workbook
            .save_to_buffer()
            .map_err(|e| ExportError::XlsxWrite(e.to_string()))?;

        Ok(ExportOutput {
            filename: "luca_export.xlsx".to_string(),
            bytes,
            exported_entries,
            warnings,
        })
    }

    /// Exports new and modified journal entries as a semicolon-delimited Windows-1254 (CP1254) CSV.
    pub fn export_csv_cp1254(
        &self,
        entries: &[JournalEntry],
        prev_exported: &[ExportedEntryRef],
    ) -> Result<ExportOutput, ExportError> {
        let (selected, exported_entries, warnings) = select_delta_entries(entries, prev_exported)?;

        let mut csv = String::new();
        csv.push_str(&LUCA_HEADERS.join(";"));
        csv.push_str("\r\n");

        for (fis_idx, entry) in selected.iter().enumerate() {
            let fis_no = fis_idx + 1;
            let tarih = entry.posting_date.format("%d.%m.%Y").to_string();
            let belge_tarihi = entry.document_date.format("%d.%m.%Y").to_string();

            for line in &entry.lines {
                let aciklama = if line.description.trim().is_empty() {
                    entry.description.as_str()
                } else {
                    line.description.as_str()
                };
                let borc = format!("{:.2}", line.debit_try.round_dp(2));
                let alacak = format!("{:.2}", line.credit_try.round_dp(2));
                let nazim = if line.is_memo_account { "E" } else { "H" };

                let fields = [
                    fis_no.to_string(),
                    tarih.clone(),
                    belge_tarihi.clone(),
                    escape_csv_field(&line.account_code),
                    escape_csv_field(aciklama),
                    borc,
                    alacak,
                    nazim.to_string(),
                ];
                csv.push_str(&fields.join(";"));
                csv.push_str("\r\n");
            }
        }

        let (encoded, _, _) = WINDOWS_1254.encode(&csv);

        Ok(ExportOutput {
            filename: "luca_export.csv".to_string(),
            bytes: encoded.into_owned(),
            exported_entries,
            warnings,
        })
    }
}

fn select_delta_entries<'a>(
    entries: &'a [JournalEntry],
    prev_exported: &[ExportedEntryRef],
) -> Result<(Vec<&'a JournalEntry>, Vec<ExportedEntryRef>, Vec<ExportWarning>), ExportError> {
    let mut prev_versions: HashMap<Uuid, u32> = HashMap::new();
    for prev in prev_exported {
        prev_versions
            .entry(prev.journal_entry_id)
            .and_modify(|ver| *ver = (*ver).max(prev.entry_version))
            .or_insert(prev.entry_version);
    }

    let mut selected = Vec::new();
    let mut exported_entries = Vec::new();
    let mut warnings = Vec::new();

    for entry in entries {
        match prev_versions.get(&entry.id).copied() {
            Some(prev_ver) if entry.entry_version <= prev_ver => {
                // Already exported at the same (or newer) version; skip to avoid duplicate Luca import.
                continue;
            }
            Some(prev_ver) => {
                warnings.push(ExportWarning {
                    journal_entry_id: entry.id,
                    code: "ModifiedAlreadyExported".to_string(),
                    message: format!(
                        "Entry {} was previously exported at v{} and is re-exported at v{}",
                        entry.id, prev_ver, entry.entry_version
                    ),
                });
                selected.push(entry);
                exported_entries.push(ExportedEntryRef {
                    journal_entry_id: entry.id,
                    entry_version: entry.entry_version,
                });
            }
            None => {
                selected.push(entry);
                exported_entries.push(ExportedEntryRef {
                    journal_entry_id: entry.id,
                    entry_version: entry.entry_version,
                });
            }
        }
    }

    if selected.is_empty() {
        return Err(ExportError::NoEntriesToExport);
    }

    Ok((selected, exported_entries, warnings))
}

fn escape_csv_field(value: &str) -> String {
    if value.contains(';') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}
