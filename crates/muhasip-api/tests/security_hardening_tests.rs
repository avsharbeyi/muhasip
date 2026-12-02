use muhasip_api::auth::{hash_password, verify_password};
use muhasip_api::vault::{decrypt_secret, encrypt_secret, VaultError};
use uuid::Uuid;

#[test]
fn argon2id_produces_unique_salted_hashes_and_verifies_correctly() {
    let hash1 = hash_password("muhasip2026");
    let hash2 = hash_password("muhasip2026");

    assert!(
        hash1.starts_with("$argon2id$"),
        "expected PHC $argon2id$ hash, got: {hash1}"
    );
    assert!(
        hash2.starts_with("$argon2id$"),
        "expected PHC $argon2id$ hash, got: {hash2}"
    );
    assert_ne!(hash1, hash2, "per-user random salt must produce unique hashes");

    assert!(verify_password("muhasip2026", &hash1));
    assert!(verify_password("muhasip2026", &hash2));
    assert!(!verify_password("wrong", &hash1));
    assert!(!verify_password("wrong", &hash2));
    assert!(!verify_password("muhasip2026", "not-a-valid-phc-hash"));
}

#[test]
fn vault_aes_gcm_aad_rejects_cross_company_or_cross_tenant_ciphertext_copy() {
    let t1 = Uuid::new_v4();
    let t2 = Uuid::new_v4();
    let c1 = Uuid::new_v4();
    let c2 = Uuid::new_v4();
    let e1 = Uuid::new_v4();
    let e2 = Uuid::new_v4();

    let plaintext = "GibPortalSifre#2026";
    let encrypted = encrypt_secret(plaintext, t1, c1, e1).expect("encrypt with AAD");

    let decrypted = decrypt_secret(&encrypted, t1, c1, e1).expect("decrypt with matching AAD");
    assert_eq!(decrypted, plaintext);

    assert!(
        matches!(
            decrypt_secret(&encrypted, t2, c1, e1),
            Err(VaultError::DecryptionFailed)
        ),
        "decrypt with wrong tenant_id must fail AAD verification"
    );
    assert!(
        matches!(
            decrypt_secret(&encrypted, t1, c2, e1),
            Err(VaultError::DecryptionFailed)
        ),
        "decrypt with wrong company_id must fail AAD verification"
    );
    assert!(
        matches!(
            decrypt_secret(&encrypted, t1, c1, e2),
            Err(VaultError::DecryptionFailed)
        ),
        "decrypt with wrong entry_id must fail AAD verification"
    );
}
