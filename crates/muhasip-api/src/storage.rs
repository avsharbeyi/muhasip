use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::sync::RwLock;
use std::time::Duration;

use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

type HmacSha256 = Hmac<Sha256>;

/// Errors produced by object storage backends.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("invalid storage object key: {0}")]
    InvalidKey(String),

    #[error("storage object not found: {0}")]
    NotFound(String),

    #[error("storage I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("storage HTTP error: {0}")]
    Http(String),
}

/// Metadata returned when an object is persisted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredObject {
    pub key: String,
    pub sha256: String,
    pub size_bytes: usize,
}

/// Pluggable object storage abstraction (local filesystem, in-memory, or MinIO/S3).
pub trait ObjectStorage: Send + Sync {
    fn put_object(&self, key: &str, bytes: &[u8]) -> Result<StoredObject, StorageError>;
    fn get_object(&self, key: &str) -> Result<Vec<u8>, StorageError>;
}

fn compute_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn validate_and_normalize_key(key: &str) -> Result<PathBuf, StorageError> {
    let trimmed = key.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.contains('\\') {
        return Err(StorageError::InvalidKey(key.to_string()));
    }

    let mut rel = PathBuf::new();
    for component in Path::new(trimmed).components() {
        match component {
            Component::Normal(part) => rel.push(part),
            Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_)
            | Component::CurDir => {
                return Err(StorageError::InvalidKey(key.to_string()));
            }
        }
    }

    if rel.as_os_str().is_empty() {
        return Err(StorageError::InvalidKey(key.to_string()));
    }

    Ok(rel)
}

/// Self-hosted local filesystem storage backend with path-traversal protection and SHA-256 digests.
#[derive(Debug, Clone)]
pub struct LocalFsStorage {
    root: PathBuf,
}

impl LocalFsStorage {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }
}

impl ObjectStorage for LocalFsStorage {
    fn put_object(&self, key: &str, bytes: &[u8]) -> Result<StoredObject, StorageError> {
        let rel = validate_and_normalize_key(key)?;
        let full_path = self.root.join(&rel);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&full_path, bytes)?;
        Ok(StoredObject {
            key: key.to_string(),
            sha256: compute_sha256_hex(bytes),
            size_bytes: bytes.len(),
        })
    }

    fn get_object(&self, key: &str) -> Result<Vec<u8>, StorageError> {
        let rel = validate_and_normalize_key(key)?;
        let full_path = self.root.join(&rel);
        fs::read(&full_path).map_err(|err| {
            if err.kind() == ErrorKind::NotFound {
                StorageError::NotFound(key.to_string())
            } else {
                StorageError::Io(err)
            }
        })
    }
}

/// In-memory object storage backend for deterministic unit and integration tests.
#[derive(Debug, Default)]
pub struct InMemoryStorage {
    objects: RwLock<HashMap<String, Vec<u8>>>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ObjectStorage for InMemoryStorage {
    fn put_object(&self, key: &str, bytes: &[u8]) -> Result<StoredObject, StorageError> {
        let _ = validate_and_normalize_key(key)?;
        let mut guard = self
            .objects
            .write()
            .expect("in-memory storage lock poisoned");
        guard.insert(key.to_string(), bytes.to_vec());
        Ok(StoredObject {
            key: key.to_string(),
            sha256: compute_sha256_hex(bytes),
            size_bytes: bytes.len(),
        })
    }

    fn get_object(&self, key: &str) -> Result<Vec<u8>, StorageError> {
        let _ = validate_and_normalize_key(key)?;
        let guard = self
            .objects
            .read()
            .expect("in-memory storage lock poisoned");
        guard
            .get(key)
            .cloned()
            .ok_or_else(|| StorageError::NotFound(key.to_string()))
    }
}

/// Configuration for self-hosted MinIO / S3-compatible path-style object storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S3MinioConfig {
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
}

impl S3MinioConfig {
    /// Reads MinIO configuration from environment variables when `S3_ENDPOINT`,
    /// `S3_ACCESS_KEY`, and `S3_SECRET_KEY` are all set and non-empty.
    pub fn from_env() -> Option<Self> {
        let endpoint = std::env::var("S3_ENDPOINT")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())?;
        let access_key = std::env::var("S3_ACCESS_KEY")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())?;
        let secret_key = std::env::var("S3_SECRET_KEY")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())?;

        let bucket = std::env::var("S3_BUCKET")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "muhasip-documents".to_string());
        let region = std::env::var("S3_REGION")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "tr-local-1".to_string());

        Some(Self {
            endpoint,
            bucket,
            region,
            access_key,
            secret_key,
        })
    }
}

/// Signed AWS Signature Version 4 headers for a single S3/MinIO HTTP request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SigV4Headers {
    pub host: String,
    pub x_amz_date: String,
    pub x_amz_content_sha256: String,
    pub authorization: String,
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac =
        HmacSha256::new_from_slice(key).expect("HMAC-SHA256 accepts keys of any length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn uri_encode_path(path: &str) -> String {
    let mut encoded = String::with_capacity(path.len());
    for byte in path.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                encoded.push(*byte as char);
            }
            other => {
                encoded.push_str(&format!("%{other:02X}"));
            }
        }
    }
    encoded
}

/// Computes deterministic AWS Signature Version 4 headers (`host`, `x-amz-date`,
/// `x-amz-content-sha256`, `Authorization`) for a path-style S3/MinIO request.
#[allow(clippy::too_many_arguments)]
pub fn sign_sigv4_headers(
    method: &str,
    host: &str,
    canonical_uri: &str,
    payload: &[u8],
    region: &str,
    access_key: &str,
    secret_key: &str,
    timestamp: DateTime<Utc>,
) -> SigV4Headers {
    let amz_date = timestamp.format("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = timestamp.format("%Y%m%d").to_string();
    let payload_hash = compute_sha256_hex(payload);

    let normalized_uri = if canonical_uri.starts_with('/') {
        uri_encode_path(canonical_uri)
    } else {
        format!("/{}", uri_encode_path(canonical_uri))
    };

    let signed_headers = "host;x-amz-content-sha256;x-amz-date";
    let canonical_headers = format!(
        "host:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{amz_date}\n"
    );

    let canonical_request = format!(
        "{method}\n{normalized_uri}\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}"
    );
    let canonical_request_hash = compute_sha256_hex(canonical_request.as_bytes());

    let credential_scope = format!("{date_stamp}/{region}/s3/aws4_request");
    let string_to_sign =
        format!("AWS4-HMAC-SHA256\n{amz_date}\n{credential_scope}\n{canonical_request_hash}");

    let k_date = hmac_sha256(format!("AWS4{secret_key}").as_bytes(), date_stamp.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));

    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={access_key}/{credential_scope}, SignedHeaders={signed_headers}, Signature={signature}"
    );

    SigV4Headers {
        host: host.to_string(),
        x_amz_date: amz_date,
        x_amz_content_sha256: payload_hash,
        authorization,
    }
}

fn extract_host_header(endpoint: &str) -> Result<String, StorageError> {
    let trimmed = endpoint.trim().trim_end_matches('/');
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| {
            StorageError::Http(format!(
                "S3_ENDPOINT must start with http:// or https://, got: {endpoint}"
            ))
        })?;
    let host = without_scheme.split('/').next().unwrap_or("").trim();
    if host.is_empty() {
        return Err(StorageError::Http(format!(
            "S3_ENDPOINT has empty host: {endpoint}"
        )));
    }
    Ok(host.to_string())
}

fn normalize_s3_key(key: &str) -> Result<String, StorageError> {
    let rel = validate_and_normalize_key(key)?;
    let mut segments = Vec::new();
    for component in rel.components() {
        if let Component::Normal(part) = component {
            let s = part
                .to_str()
                .ok_or_else(|| StorageError::InvalidKey(key.to_string()))?;
            segments.push(s);
        }
    }
    if segments.is_empty() {
        return Err(StorageError::InvalidKey(key.to_string()));
    }
    Ok(segments.join("/"))
}

fn run_async<F, T>(fut: F) -> Result<T, StorageError>
where
    F: std::future::Future<Output = Result<T, StorageError>> + Send + 'static,
    T: Send + 'static,
{
    match tokio::runtime::Handle::try_current() {
        Ok(handle) if handle.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => {
            tokio::task::block_in_place(|| handle.block_on(fut))
        }
        _ => std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|err| StorageError::Http(format!("failed to build tokio runtime: {err}")))?;
            rt.block_on(fut)
        })
        .join()
        .map_err(|_| StorageError::Http("S3 I/O worker thread panicked".to_string()))?,
    }
}

/// Self-hosted MinIO / S3-compatible object storage adapter using pure-Rust AWS SigV4 signing
/// and path-style URLs (`{endpoint}/{bucket}/{key}`).
#[derive(Debug, Clone)]
pub struct S3MinioStorage {
    config: S3MinioConfig,
    endpoint_base: String,
    host: String,
    client: reqwest::Client,
}

impl S3MinioStorage {
    pub fn new(config: S3MinioConfig) -> Result<Self, StorageError> {
        let endpoint_base = config.endpoint.trim().trim_end_matches('/').to_string();
        let host = extract_host_header(&endpoint_base)?;
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|err| StorageError::Http(format!("failed to build HTTP client: {err}")))?;

        Ok(Self {
            config,
            endpoint_base,
            host,
            client,
        })
    }

    fn canonical_uri_for(&self, normalized_key: &str) -> String {
        format!("/{}/{}", self.config.bucket, normalized_key)
    }
}

impl ObjectStorage for S3MinioStorage {
    fn put_object(&self, key: &str, bytes: &[u8]) -> Result<StoredObject, StorageError> {
        let normalized_key = normalize_s3_key(key)?;
        let canonical_uri = self.canonical_uri_for(&normalized_key);
        let url = format!("{}{}", self.endpoint_base, uri_encode_path(&canonical_uri));
        let headers = sign_sigv4_headers(
            "PUT",
            &self.host,
            &canonical_uri,
            bytes,
            &self.config.region,
            &self.config.access_key,
            &self.config.secret_key,
            Utc::now(),
        );

        let client = self.client.clone();
        let body = bytes.to_vec();
        let size_bytes = body.len();
        let sha256 = headers.x_amz_content_sha256.clone();

        run_async(async move {
            let resp = client
                .put(&url)
                .header("host", &headers.host)
                .header("x-amz-date", &headers.x_amz_date)
                .header("x-amz-content-sha256", &headers.x_amz_content_sha256)
                .header("authorization", &headers.authorization)
                .header("content-type", "application/octet-stream")
                .body(body)
                .send()
                .await
                .map_err(|err| StorageError::Http(format!("PUT {url} failed: {err}")))?;

            let status = resp.status();
            if !status.is_success() {
                let err_body = resp.text().await.unwrap_or_default();
                return Err(StorageError::Http(format!(
                    "PUT {url} returned HTTP {status}: {err_body}"
                )));
            }
            Ok(())
        })?;

        Ok(StoredObject {
            key: key.to_string(),
            sha256,
            size_bytes,
        })
    }

    fn get_object(&self, key: &str) -> Result<Vec<u8>, StorageError> {
        let normalized_key = normalize_s3_key(key)?;
        let canonical_uri = self.canonical_uri_for(&normalized_key);
        let url = format!("{}{}", self.endpoint_base, uri_encode_path(&canonical_uri));
        let headers = sign_sigv4_headers(
            "GET",
            &self.host,
            &canonical_uri,
            b"",
            &self.config.region,
            &self.config.access_key,
            &self.config.secret_key,
            Utc::now(),
        );

        let client = self.client.clone();
        let key_owned = key.to_string();

        run_async(async move {
            let resp = client
                .get(&url)
                .header("host", &headers.host)
                .header("x-amz-date", &headers.x_amz_date)
                .header("x-amz-content-sha256", &headers.x_amz_content_sha256)
                .header("authorization", &headers.authorization)
                .send()
                .await
                .map_err(|err| StorageError::Http(format!("GET {url} failed: {err}")))?;

            let status = resp.status();
            if status == StatusCode::NOT_FOUND {
                return Err(StorageError::NotFound(key_owned));
            }
            if !status.is_success() {
                let err_body = resp.text().await.unwrap_or_default();
                return Err(StorageError::Http(format!(
                    "GET {url} returned HTTP {status}: {err_body}"
                )));
            }

            let bytes = resp
                .bytes()
                .await
                .map_err(|err| StorageError::Http(format!("GET {url} body read failed: {err}")))?;
            Ok(bytes.to_vec())
        })
    }
}
