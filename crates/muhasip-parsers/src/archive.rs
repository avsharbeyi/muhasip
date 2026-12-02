use std::io::{Cursor, Read};

use zip::ZipArchive;

use crate::ParserError;

const DEFAULT_MAX_FILES: usize = 1000;
const DEFAULT_MAX_TOTAL_BYTES: u64 = 100 * 1024 * 1024;
const DEFAULT_MAX_COMPRESSION_RATIO: u64 = 100;
const CHUNK_SIZE: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZipLimits {
    pub max_files: usize,
    pub max_total_bytes: u64,
    pub max_compression_ratio: u64,
}

impl Default for ZipLimits {
    fn default() -> Self {
        Self {
            max_files: DEFAULT_MAX_FILES,
            max_total_bytes: DEFAULT_MAX_TOTAL_BYTES,
            max_compression_ratio: DEFAULT_MAX_COMPRESSION_RATIO,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedArchiveFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

fn validate_archive_path(name: &str, is_dir: bool) -> Result<(), ParserError> {
    if name.is_empty() || name.contains('\0') || name.starts_with('/') || name.contains('\\') {
        return Err(ParserError::UnsafeArchivePath(name.to_owned()));
    }

    let raw = name.as_bytes();
    if raw.len() >= 2 && raw[1] == b':' && raw[0].is_ascii_alphabetic() {
        return Err(ParserError::UnsafeArchivePath(name.to_owned()));
    }

    let trimmed = if is_dir {
        name.trim_end_matches('/')
    } else {
        name
    };
    if trimmed.is_empty() {
        return Err(ParserError::UnsafeArchivePath(name.to_owned()));
    }

    for segment in trimmed.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(ParserError::UnsafeArchivePath(name.to_owned()));
        }
    }

    Ok(())
}

fn check_compression_ratio(
    name: &str,
    read_bytes: u64,
    compressed_size: u64,
    max_ratio: u64,
) -> Result<(), ParserError> {
    if compressed_size == 0 {
        if read_bytes > 0 {
            return Err(ParserError::ArchiveLimitExceeded(format!(
                "entry '{name}' has compressed size 0 but produced {read_bytes} bytes"
            )));
        }
        return Ok(());
    }

    if read_bytes > compressed_size.saturating_mul(max_ratio) {
        return Err(ParserError::ArchiveLimitExceeded(format!(
            "entry '{name}' exceeded max compression ratio {max_ratio}"
        )));
    }

    Ok(())
}

/// Safely unpacks a ZIP archive in memory while enforcing path safety, file count,
/// total extracted byte count, and compression ratio limits via bounded chunk reads.
pub fn unpack_zip_safely(
    bytes: &[u8],
    limits: ZipLimits,
) -> Result<Vec<ExtractedArchiveFile>, ParserError> {
    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| ParserError::ArchiveCorrupt(e.to_string()))?;

    let max_entries = limits.max_files.saturating_mul(4).saturating_add(64);
    if archive.len() > max_entries {
        return Err(ParserError::ArchiveLimitExceeded(format!(
            "archive entry count {} exceeds safe entry bound {max_entries}",
            archive.len()
        )));
    }

    let mut extracted = Vec::new();
    let mut total_bytes_read: u64 = 0;
    let mut file_count: usize = 0;
    let mut buf = [0u8; CHUNK_SIZE];

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| ParserError::ArchiveCorrupt(e.to_string()))?;

        let name = entry.name().to_owned();
        let is_dir = entry.is_dir();
        validate_archive_path(&name, is_dir)?;
        if entry.enclosed_name().is_none()
            || entry.unix_mode().is_some_and(|m| (m & 0o170000) == 0o120000)
        {
            return Err(ParserError::UnsafeArchivePath(name));
        }

        if is_dir {
            continue;
        }

        file_count += 1;
        if file_count > limits.max_files {
            return Err(ParserError::ArchiveLimitExceeded(format!(
                "file count exceeds limit {}",
                limits.max_files
            )));
        }

        let compressed_size = entry.compressed_size();
        let mut file_bytes = Vec::new();
        let mut file_bytes_read: u64 = 0;

        loop {
            let n = entry
                .read(&mut buf)
                .map_err(|e| ParserError::ArchiveCorrupt(e.to_string()))?;
            if n == 0 {
                break;
            }

            let chunk_len = n as u64;
            total_bytes_read = total_bytes_read.checked_add(chunk_len).ok_or_else(|| {
                ParserError::ArchiveLimitExceeded("total extracted bytes overflow".to_owned())
            })?;
            if total_bytes_read > limits.max_total_bytes {
                return Err(ParserError::ArchiveLimitExceeded(format!(
                    "total extracted bytes exceed limit {}",
                    limits.max_total_bytes
                )));
            }

            file_bytes_read = file_bytes_read.saturating_add(chunk_len);
            check_compression_ratio(
                &name,
                file_bytes_read,
                compressed_size,
                limits.max_compression_ratio,
            )?;

            file_bytes.extend_from_slice(&buf[..n]);
        }

        extracted.push(ExtractedArchiveFile {
            path: name,
            bytes: file_bytes,
        });
    }

    Ok(extracted)
}
