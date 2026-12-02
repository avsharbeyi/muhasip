pub mod luca;
pub mod preflight;

use thiserror::Error;

pub use luca::{
    ExportAdapter, ExportOutput, ExportWarning, ExportedEntryRef, LucaExportAdapter,
};
pub use preflight::{PreFlightIssue, PreFlightReport, PreFlightSeverity, PreFlightValidator};

/// Errors produced by Pre-Flight validation and Luca export adapters.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExportError {
    #[error("pre-flight validation failed with {} issue(s)", .0.len())]
    PreFlightFailed(Vec<PreFlightIssue>),

    #[error("failed to write XLSX workbook: {0}")]
    XlsxWrite(String),

    #[error("no new or modified entries to export")]
    NoEntriesToExport,
}
