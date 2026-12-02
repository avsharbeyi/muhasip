use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

const DEV_VAULT_SEED_KEY: &str = "muhasip-dev-vault-master-key-change-in-prod";

/// Errors produced by AES-256-GCM vault encryption/decryption.
#[derive(Debug, Error)]
pub enum VaultError {
    #[error("vault encryption failed")]
    EncryptionFailed,

    #[error("vault decryption or authentication failed")]
    DecryptionFailed,

    #[error("decrypted vault secret is not valid UTF-8")]
    InvalidUtf8,
}

/// AES-256-GCM encrypted secret payload (96-bit random nonce + authenticated ciphertext).
///
/// Never holds plaintext credentials at rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedSecret {
    pub nonce: [u8; 12],
    pub ciphertext: Vec<u8>,
}

fn derive_master_key() -> [u8; 32] {
    let seed = std::env::var("VAULT_MASTER_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEV_VAULT_SEED_KEY.to_string());
    derive_key_from_seed(&seed)
}

fn derive_key_from_seed(seed: &str) -> [u8; 32] {
    let digest = Sha256::digest(seed.as_bytes());
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest);
    key
}

fn build_aad(tenant_id: Uuid, company_id: Uuid, entry_id: Uuid) -> String {
    format!("{tenant_id}:{company_id}:{entry_id}")
}

/// Encrypts `plaintext` using AES-256-GCM with a cryptographically random 96-bit nonce,
/// key derived from `VAULT_MASTER_KEY` (or the development seed key), and AAD bound to
/// `(tenant_id, company_id, entry_id)` to prevent cross-tenant or cross-company ciphertext copy.
pub fn encrypt_secret(
    plaintext: &str,
    tenant_id: Uuid,
    company_id: Uuid,
    entry_id: Uuid,
) -> Result<EncryptedSecret, VaultError> {
    let key_bytes = derive_master_key();
    encrypt_secret_with_key(plaintext, &key_bytes, tenant_id, company_id, entry_id)
}

/// Decrypts an [`EncryptedSecret`] using AES-256-GCM with key derived from `VAULT_MASTER_KEY`
/// (or the development seed key) and verifies the AAD binding `(tenant_id, company_id, entry_id)`.
pub fn decrypt_secret(
    encrypted: &EncryptedSecret,
    tenant_id: Uuid,
    company_id: Uuid,
    entry_id: Uuid,
) -> Result<String, VaultError> {
    let key_bytes = derive_master_key();
    decrypt_secret_with_key(encrypted, &key_bytes, tenant_id, company_id, entry_id)
}

/// Encrypts `plaintext` with an explicit 256-bit key, fresh random 96-bit nonce,
/// and AAD bound to `(tenant_id, company_id, entry_id)`.
pub fn encrypt_secret_with_key(
    plaintext: &str,
    key_bytes: &[u8; 32],
    tenant_id: Uuid,
    company_id: Uuid,
    entry_id: Uuid,
) -> Result<EncryptedSecret, VaultError> {
    let key = Key::<Aes256Gcm>::from_slice(key_bytes);
    let cipher = Aes256Gcm::new(key);

    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let aad = build_aad(tenant_id, company_id, entry_id);

    let ciphertext = cipher
        .encrypt(
            nonce,
            Payload {
                msg: plaintext.as_bytes(),
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| VaultError::EncryptionFailed)?;

    Ok(EncryptedSecret {
        nonce: nonce_bytes,
        ciphertext,
    })
}

/// Decrypts `encrypted` with an explicit 256-bit key and verifies the GCM authentication tag
/// and AAD binding `(tenant_id, company_id, entry_id)`.
pub fn decrypt_secret_with_key(
    encrypted: &EncryptedSecret,
    key_bytes: &[u8; 32],
    tenant_id: Uuid,
    company_id: Uuid,
    entry_id: Uuid,
) -> Result<String, VaultError> {
    let key = Key::<Aes256Gcm>::from_slice(key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(&encrypted.nonce);
    let aad = build_aad(tenant_id, company_id, entry_id);

    let plaintext_bytes = cipher
        .decrypt(
            nonce,
            Payload {
                msg: encrypted.ciphertext.as_ref(),
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| VaultError::DecryptionFailed)?;

    String::from_utf8(plaintext_bytes).map_err(|_| VaultError::InvalidUtf8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_tamper_detection() {
        let key = derive_key_from_seed("test-vault-seed-key");
        let secret = "GibSifre#2026!";
        let tenant_id = Uuid::new_v4();
        let company_id = Uuid::new_v4();
        let entry_id = Uuid::new_v4();

        let enc1 =
            encrypt_secret_with_key(secret, &key, tenant_id, company_id, entry_id).expect("enc 1");
        let enc2 =
            encrypt_secret_with_key(secret, &key, tenant_id, company_id, entry_id).expect("enc 2");
        assert_ne!(enc1.nonce, enc2.nonce, "nonces must be random per secret");
        assert_ne!(enc1.ciphertext, enc2.ciphertext);

        let dec =
            decrypt_secret_with_key(&enc1, &key, tenant_id, company_id, entry_id).expect("decrypt");
        assert_eq!(dec, secret);

        let mut tampered = enc1.clone();
        tampered.ciphertext[0] ^= 0xFF;
        assert!(matches!(
            decrypt_secret_with_key(&tampered, &key, tenant_id, company_id, entry_id),
            Err(VaultError::DecryptionFailed)
        ));
    }
}
