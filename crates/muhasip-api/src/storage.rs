use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Errors produced by object storage backends.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("invalid storage object key: {0}")]
    InvalidKey(String),

    #[error("storage object not found: {0}")]
    NotFound(String),

    #[error("storage I/O error: {0}")]
    Io(#[from] std::io::Error),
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
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.starts_with('\\') {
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
