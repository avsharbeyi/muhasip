use std::sync::Arc;

use argon2::password_hash::{
    rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};
use argon2::Argon2;
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::{ApiError, AppState};

/// RBAC roles within Merdiban (PlatformAdmin for super-admin control plane, plus SMMM office roles).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    PlatformAdmin,
    OfficeOwner,
    Accountant,
    Intern,
    ClientReadOnly,
}

impl Role {
    /// Returns true only for Merdiban platform super-administrators.
    pub fn is_platform_admin(self) -> bool {
        matches!(self, Self::PlatformAdmin)
    }

    /// Returns true if the role is allowed to create/mutate companies or import chart of accounts.
    pub fn can_mutate_companies(self) -> bool {
        !matches!(self, Self::ClientReadOnly | Self::PlatformAdmin)
    }

    /// Returns true if the role is allowed to upload documents (OfficeOwner, Accountant, Intern).
    pub fn can_upload_documents(self) -> bool {
        !matches!(self, Self::ClientReadOnly | Self::PlatformAdmin)
    }

    /// Returns true if the role is allowed to approve/reopen vouchers, manage memory, or export.
    pub fn can_smmm_approve_or_export(self) -> bool {
        matches!(self, Self::OfficeOwner | Self::Accountant)
    }
}

/// Verified tenant/user identity extracted from an HS256 JWT on every protected route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthContext {
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    pub role: Role,
}

#[derive(Debug, Serialize, Deserialize)]
struct JwtClaims {
    sub: Uuid,
    tid: Uuid,
    role: Role,
    iat: usize,
    exp: usize,
}

/// HS256 JWT issuer and verifier.
#[derive(Clone)]
pub struct JwtService {
    secret: Arc<String>,
}

impl JwtService {
    pub fn new(secret: String) -> Self {
        Self {
            secret: Arc::new(secret),
        }
    }

    pub fn issue_token(&self, ctx: &AuthContext) -> Result<String, ApiError> {
        let now = Utc::now();
        let exp = now + Duration::hours(24);
        let claims = JwtClaims {
            sub: ctx.user_id,
            tid: ctx.tenant_id,
            role: ctx.role,
            iat: now.timestamp().max(0) as usize,
            exp: exp.timestamp().max(0) as usize,
        };

        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|e| ApiError::Internal(format!("failed to issue JWT: {e}")))
    }

    pub fn verify_token(&self, token: &str) -> Result<AuthContext, ApiError> {
        let validation = Validation::new(Algorithm::HS256);
        let data = decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &validation,
        )
        .map_err(|_| ApiError::Unauthorized("invalid or expired token".to_string()))?;

        Ok(AuthContext {
            tenant_id: data.claims.tid,
            user_id: data.claims.sub,
            role: data.claims.role,
        })
    }
}

/// Computes an Argon2id PHC password hash with a cryptographically random per-user salt.
pub fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("Argon2id password hashing failed")
        .to_string()
}

/// Verifies a plaintext password against a stored Argon2id PHC hash.
pub fn verify_password(password: &str, expected_hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(expected_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

impl FromRequestParts<AppState> for AuthContext {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header_value = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                ApiError::Unauthorized("missing Authorization header".to_string())
            })?;

        let token = header_value
            .strip_prefix("Bearer ")
            .or_else(|| header_value.strip_prefix("bearer "))
            .ok_or_else(|| {
                ApiError::Unauthorized("Authorization header must use Bearer scheme".to_string())
            })?;

        state.jwt.verify_token(token.trim())
    }
}
