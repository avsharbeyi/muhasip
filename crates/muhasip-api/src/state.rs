use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, RwLock};

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use muhasip_billing::{PlanTier, TenantUsage};
use muhasip_domain::{CompanyAccount, CompanyProfile, NormalizedDocument};
use muhasip_export::{ExportedEntryRef, PreFlightIssue, PreFlightSeverity};
use muhasip_ledger::JournalEntry;
use muhasip_rules::{MemoryStore, NaceRuleSet, RuleEngine};
use muhasip_tax_params::{TaxParamRegistry, TaxParameters};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use uuid::Uuid;

use crate::auth::{hash_password, JwtService, Role};
use crate::storage::{InMemoryStorage, ObjectStorage};

/// Serializable DTO for a Phase 1 Pre-Flight validation issue returned on HTTP 422.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreFlightIssueDto {
    pub entry_id: Uuid,
    pub severity: String,
    pub code: String,
    pub message: String,
}

impl From<&PreFlightIssue> for PreFlightIssueDto {
    fn from(issue: &PreFlightIssue) -> Self {
        let severity = match issue.severity {
            PreFlightSeverity::Error => "error",
            PreFlightSeverity::Warning => "warning",
        };
        Self {
            entry_id: issue.entry_id,
            severity: severity.to_string(),
            code: issue.code.clone(),
            message: issue.message.clone(),
        }
    }
}

/// Unified HTTP API error mapped cleanly to JSON responses.
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    #[error("forbidden: {0}")]
    Forbidden(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("bad request: {0}")]
    BadRequest(String),

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("pre-flight validation failed with {} issue(s)", .0.len())]
    PreFlightFailed(Vec<PreFlightIssueDto>),

    #[error("quota exceeded for {resource}: {used} > {hard_limit}")]
    QuotaExceeded {
        resource: String,
        used: u32,
        hard_limit: u32,
    },

    #[error("internal server error: {0}")]
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match &self {
            Self::PreFlightFailed(issues) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({
                    "error": self.to_string(),
                    "issues": issues,
                })),
            )
                .into_response(),
            _ => {
                let status = match &self {
                    Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
                    Self::Forbidden(_) => StatusCode::FORBIDDEN,
                    Self::NotFound(_) => StatusCode::NOT_FOUND,
                    Self::BadRequest(_) => StatusCode::BAD_REQUEST,
                    Self::Conflict(_) => StatusCode::CONFLICT,
                    Self::QuotaExceeded { .. } => StatusCode::PAYMENT_REQUIRED,
                    Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
                    Self::PreFlightFailed(_) => unreachable!(),
                };

                (status, Json(json!({ "error": self.to_string() }))).into_response()
            }
        }
    }
}

/// Tenant accounting office record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantRecord {
    pub id: Uuid,
    pub name: String,
    pub plan_tier: PlanTier,
    pub usage: TenantUsage,
}

/// Tenant user record.
#[derive(Debug, Clone)]
pub struct UserRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub role: Role,
}

/// Taxpayer company owned by a specific tenant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub title: String,
    pub tax_office: String,
    pub tax_year: Option<u16>,
    pub profile: CompanyProfile,
}

/// Processing status for an ingested document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentStatus {
    NeedsReview,
    Queued,
    WrongCompanyVkn,
}

/// Raw uploaded file tracked for SHA-256 deduplication and object storage reference.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentFileRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub filename: String,
    pub sha256: String,
    pub storage_key: String,
    pub size_bytes: usize,
    pub created_at: DateTime<Utc>,
}

/// Logical document extracted from an uploaded file (or from inside a ZIP archive).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub file_id: Uuid,
    pub filename: String,
    pub ettn: Option<String>,
    pub status: DocumentStatus,
    pub normalized: Option<NormalizedDocument>,
    pub created_at: DateTime<Utc>,
}

/// Background job type enqueued when deterministic processing requires OCR or AI classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionJobType {
    ClassifyItems,
    OcrExtract,
}

/// Queued extraction/classification job record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionJobRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub document_id: Uuid,
    pub job_type: ExtractionJobType,
    pub status: String,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
}

/// Export batch record storing exported entry references for delta-only Luca exports.
#[derive(Debug, Clone)]
pub struct ExportBatchRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub format: String,
    pub filename: String,
    pub exported_entries: Vec<ExportedEntryRef>,
    pub created_at: DateTime<Utc>,
}

/// Non-PII audit log entry tracking SMMM approval, reopen, memory, and export actions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub actor_user_id: Uuid,
    pub action: String,
    pub entity_id: Uuid,
    pub created_at: DateTime<Utc>,
}

/// Well-known Turkish mega-vendor VKNs (fuel, retail, marketplaces) where `VknOnly` memory is forbidden.
pub fn default_mega_vendor_vkns() -> Vec<String> {
    vec![
        "6490039946".to_string(), // Shell & Turcas Petrol A.Ş.
        "6440072907".to_string(), // Opet Petrolcülük A.Ş.
        "7290015014".to_string(), // Petrol Ofisi A.Ş.
        "6220529513".to_string(), // Migros Ticaret A.Ş.
        "1750051846".to_string(), // BİM Birleşik Mağazalar A.Ş.
        "3130557669".to_string(), // DSM Grup (Trendyol)
        "2650089413".to_string(), // D-Market (Hepsiburada)
        "0680886689".to_string(), // Amazon Turkey
    ]
}

/// In-memory tenant-scoped store ready to be swapped for PostgreSQL/RLS repository.
#[derive(Debug, Default)]
pub struct TenantStore {
    pub tenants: HashMap<Uuid, TenantRecord>,
    pub users_by_email: HashMap<String, UserRecord>,
    pub companies: HashMap<Uuid, CompanyRecord>,
    pub accounts: HashMap<(Uuid, Uuid), Vec<CompanyAccount>>,
    pub document_files: HashMap<(Uuid, Uuid), Vec<DocumentFileRecord>>,
    pub documents: HashMap<(Uuid, Uuid), Vec<DocumentRecord>>,
    pub extraction_jobs: HashMap<(Uuid, Uuid), Vec<ExtractionJobRecord>>,
    pub memory_stores: HashMap<(Uuid, Uuid), MemoryStore>,
    pub vouchers: HashMap<(Uuid, Uuid), Vec<JournalEntry>>,
    pub export_batches: HashMap<(Uuid, Uuid), Vec<ExportBatchRecord>>,
    pub audit_logs: HashMap<Uuid, Vec<AuditLogEntry>>,
}

impl TenantStore {
    /// Appends a non-PII audit log entry under `tenant_id`.
    pub fn append_audit_log(
        &mut self,
        tenant_id: Uuid,
        actor_user_id: Uuid,
        action: impl Into<String>,
        entity_id: Uuid,
    ) {
        self.audit_logs
            .entry(tenant_id)
            .or_default()
            .push(AuditLogEntry {
                id: Uuid::new_v4(),
                tenant_id,
                actor_user_id,
                action: action.into(),
                entity_id,
                created_at: Utc::now(),
            });
    }
}

/// Shared application state injected into Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub jwt: JwtService,
    pub tax_params: Arc<TaxParamRegistry>,
    pub rule_engine: Arc<RuleEngine>,
    pub storage: Arc<dyn ObjectStorage>,
    pub store: Arc<RwLock<TenantStore>>,
}

impl AppState {
    /// Builds an `AppState` seeded with the demo SMMM office (`smmm@ofis.com.tr` / `muhasip2026`,
    /// `PlanTier::Ofis30`) and `InMemoryStorage`.
    pub fn with_demo_seed() -> Self {
        Self::with_demo_seed_and_storage(Arc::new(InMemoryStorage::new()))
    }

    /// Builds a demo-seeded `AppState` backed by a custom [`ObjectStorage`] implementation.
    pub fn with_demo_seed_and_storage(storage: Arc<dyn ObjectStorage>) -> Self {
        let secret = std::env::var("JWT_SECRET")
            .unwrap_or_else(|_| "muhasip-dev-jwt-secret-change-in-prod".to_string());
        let tax_params = Arc::new(load_tax_params_with_fallback());
        let rule_engine = Arc::new(RuleEngine::new(load_nace_rules_with_fallback()));

        let state = Self {
            jwt: JwtService::new(secret),
            tax_params,
            rule_engine,
            storage,
            store: Arc::new(RwLock::new(TenantStore::default())),
        };

        let demo_tenant_id = state.register_tenant("Demo SMMM Ofisi", PlanTier::Ofis30);
        state.register_user(
            demo_tenant_id,
            "smmm@ofis.com.tr",
            "muhasip2026",
            Role::OfficeOwner,
        );

        state
    }

    /// Registers a new tenant office and returns its generated UUID.
    pub fn register_tenant(&self, name: impl Into<String>, plan_tier: PlanTier) -> Uuid {
        let id = Uuid::new_v4();
        let record = TenantRecord {
            id,
            name: name.into(),
            plan_tier,
            usage: TenantUsage::default(),
        };
        let mut store = self.store.write().expect("tenant store lock poisoned");
        store.tenants.insert(id, record);
        id
    }

    /// Registers a user under `tenant_id` and updates the tenant's active user count.
    pub fn register_user(
        &self,
        tenant_id: Uuid,
        email: impl Into<String>,
        password: &str,
        role: Role,
    ) -> Uuid {
        let id = Uuid::new_v4();
        let normalized_email = email.into().trim().to_ascii_lowercase();
        let user = UserRecord {
            id,
            tenant_id,
            email: normalized_email.clone(),
            password_hash: hash_password(password),
            role,
        };
        let mut store = self.store.write().expect("tenant store lock poisoned");
        store.users_by_email.insert(normalized_email, user);
        if let Some(tenant) = store.tenants.get_mut(&tenant_id) {
            tenant.usage.active_users = tenant.usage.active_users.saturating_add(1);
        }
        id
    }
}

fn load_tax_params_with_fallback() -> TaxParamRegistry {
    for candidate in ["tax-data", "../../tax-data"] {
        let dir = Path::new(candidate);
        if dir.is_dir() {
            if let Ok(registry) = TaxParamRegistry::load_from_dir(dir) {
                return registry;
            }
        }
    }

    let fallback = TaxParameters {
        effective_from: NaiveDate::from_ymd_opt(2026, 1, 1).expect("valid date"),
        vat_rates: vec![
            Decimal::new(1, 2),
            Decimal::new(10, 2),
            Decimal::new(20, 2),
        ],
        passenger_car_deductible_ratio: Decimal::new(70, 2),
        passenger_car_kkeg_ratio: Decimal::new(30, 2),
        passenger_car_monthly_rent_cap_try: Decimal::new(47_000, 0),
        passenger_car_otv_kdv_expense_cap_try: Decimal::new(1_200_000, 0),
        passenger_car_depr_cap_excl_tax_try: Decimal::new(1_380_000, 0),
        passenger_car_depr_cap_incl_tax_try: Decimal::new(2_600_000, 0),
        fixed_asset_direct_expense_limit_try: Decimal::new(12_000, 0),
        rent_withholding_rate: Decimal::new(20, 2),
        smm_withholding_rate: Decimal::new(20, 2),
    };

    TaxParamRegistry::from_snapshots(vec![fallback]).expect("fallback tax parameters must be valid")
}

fn load_nace_rules_with_fallback() -> NaceRuleSet {
    for candidate in ["tax-data/nace_rules.toml", "../../tax-data/nace_rules.toml"] {
        let path = Path::new(candidate);
        if path.is_file() {
            if let Ok(rules) = NaceRuleSet::load_from_file(path) {
                return rules;
            }
        }
    }
    NaceRuleSet::default()
}
