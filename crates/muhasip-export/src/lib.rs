pub mod gib_bdp;
pub mod kdv_iade;
pub mod luca;
pub mod luca_isletme;
pub mod preflight;

use thiserror::Error;

pub use gib_bdp::{
    compute_kdv1_from_single_entry, compute_kdv1_from_vouchers, compute_kdv2_from_vouchers,
    generate_gib_bdp_kdv1_xml, generate_gib_bdp_kdv2_xml, BdpTaxpayerInfo, BdpXmlOutput,
    Kdv1Summary, Kdv2Summary,
};
pub use kdv_iade::{
    export_indirilecek_kdv_xlsx, export_yuklenilen_kdv_xlsx,
    extract_indirilecek_kdv_rows_from_vouchers, IndirilecekKdvRow, YuklenilenKdvExport,
    YuklenilenKdvRow,
};
pub use luca::{
    ExportAdapter, ExportOutput, ExportWarning, ExportedEntryRef, LucaExportAdapter,
};
pub use luca_isletme::export_luca_isletme_csv_cp1254;
pub use preflight::{PreFlightIssue, PreFlightReport, PreFlightSeverity, PreFlightValidator};

/// Errors produced by Pre-Flight validation, Luca export adapters, and GİB BDP XML generators.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExportError {
    #[error("pre-flight validation failed with {} issue(s)", .0.len())]
    PreFlightFailed(Vec<PreFlightIssue>),

    #[error("failed to write XLSX workbook: {0}")]
    XlsxWrite(String),

    #[error("no new or modified entries to export")]
    NoEntriesToExport,

    #[error("invalid BDP taxpayer info: {0}")]
    InvalidBdpInput(String),
}
