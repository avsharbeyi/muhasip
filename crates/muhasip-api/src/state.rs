use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use muhasip_billing::{PlanTier, TenantUsage};
use muhasip_domain::{
    BookType, CompanyAccount, CompanyProfile, KkegExpensePolicy, NormalizedDocument,
};
use muhasip_export::{ExportedEntryRef, PreFlightIssue, PreFlightSeverity};
use muhasip_ledger::{
    build_single_entry_records, build_tdhp_voucher, CounterpartyAccounts, JournalEntry,
    OpeningBalance, SingleEntryOutcome, SingleEntryRecord,
};
use muhasip_rules::{
    ClassifiedLine, ExpensePolicy, MemoryStore, NaceRuleSet, RuleEngine, RuleOutcome,
};
use muhasip_tax_params::{TaxParamRegistry, TaxParameters};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use uuid::Uuid;

use crate::auth::{hash_password, JwtService, Role};
use crate::db::TenantDb;
use crate::storage::{InMemoryStorage, ObjectStorage};
use crate::vault::EncryptedSecret;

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

impl From<crate::storage::StorageError> for ApiError {
    fn from(err: crate::storage::StorageError) -> Self {
        match err {
            crate::storage::StorageError::InvalidKey(key) => {
                Self::BadRequest(format!("invalid storage object key: {key}"))
            }
            crate::storage::StorageError::NotFound(key) => {
                Self::NotFound(format!("storage object not found: {key}"))
            }
            crate::storage::StorageError::Io(io_err) => {
                Self::Internal(format!("storage I/O error: {io_err}"))
            }
            crate::storage::StorageError::Http(http_err) => {
                Self::Internal(format!("storage HTTP error: {http_err}"))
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
    #[serde(default)]
    pub extra_ocr_credits: u32,
    #[serde(default)]
    pub suspended: bool,
}

/// Tenant user record.
#[derive(Debug, Clone, Serialize, Deserialize)]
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

/// Queued extraction/classification job record with lease fencing metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionJobRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub document_id: Uuid,
    pub job_type: ExtractionJobType,
    pub status: String,
    pub payload: Value,
    pub lease_token: Option<String>,
    pub leased_by: Option<String>,
    pub lease_expires_at: Option<DateTime<Utc>>,
    pub attempt_count: u32,
    pub confidence: Option<Decimal>,
    pub result: Option<Value>,
    pub created_at: DateTime<Utc>,
}

/// Lease payload handed to a self-hosted `worker-ai` instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeasedJob {
    pub job_id: Uuid,
    pub lease_token: String,
    pub job_type: ExtractionJobType,
    pub company_nace: String,
    pub payload: Value,
    pub download_path: String,
}

/// Response returned after a worker successfully completes a leased job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletedJobSummary {
    pub job_id: Uuid,
    pub document_id: Uuid,
    pub status: String,
    pub document_status: DocumentStatus,
    pub confidence: Decimal,
}

/// Export batch record storing exported entry references for delta-only Luca exports.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportBatchRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub format: String,
    pub filename: String,
    pub exported_entries: Vec<ExportedEntryRef>,
    pub created_at: DateTime<Utc>,
}

/// Non-PII audit log entry tracking SMMM approval, reopen, memory, vault reveal, and export actions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub actor_user_id: Uuid,
    pub action: String,
    pub entity_id: Uuid,
    pub created_at: DateTime<Utc>,
}

/// Encrypted portal credential stored in the SMMM vault (AES-256-GCM at rest; never plaintext).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEntryRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub label: String,
    pub portal_type: String,
    pub username: String,
    pub encrypted_secret: EncryptedSecret,
    pub expires_at: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
}

/// Processing status of a Turkish E-Tebligat (electronic tax/official notification).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ENotificationStatus {
    #[default]
    Unread,
    Read,
    Actioned,
}

/// Statutory E-Tebligat record tracking VUK md. 107/A 5-day deemed service and 30-day objection deadline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ENotificationRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub sender: String,
    pub subject: String,
    pub reference_no: Option<String>,
    pub sent_date: NaiveDate,
    pub deemed_served_date: NaiveDate,
    pub objection_deadline: NaiveDate,
    pub status: ENotificationStatus,
    pub created_at: DateTime<Utc>,
}

/// Lifecycle status of a Merdiban office membership application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationStatus {
    PendingReview,
    ApprovedAwaitingPayment,
    Active,
    Rejected,
}

/// Public membership application submitted on merdiban.com.tr before admin & payment approval.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembershipApplication {
    pub id: Uuid,
    pub tracking_code: String,
    pub office_name: String,
    pub contact_name: String,
    pub email: String,
    pub phone: String,
    pub tax_id: String,
    pub city: String,
    pub requested_plan: PlanTier,
    pub billing_cycle: String,
    pub estimated_companies: u32,
    pub notes: Option<String>,
    /// Argon2id hash of the applicant's chosen password (persisted in store; stripped from API DTOs).
    pub password_hash: String,
    pub status: ApplicationStatus,
    pub quoted_amount_try: Decimal,
    pub payment_reference: Option<String>,
    pub admin_note: Option<String>,
    pub activated_tenant_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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

mod tuple_uuid_map {
    use std::collections::HashMap;

    use serde::de::Error as _;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use uuid::Uuid;

    pub fn serialize<S, V>(map: &HashMap<(Uuid, Uuid), V>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        V: Serialize,
    {
        let string_map: HashMap<String, &V> = map
            .iter()
            .map(|((a, b), v)| (format!("{a}:{b}"), v))
            .collect();
        string_map.serialize(serializer)
    }

    pub fn deserialize<'de, D, V>(deserializer: D) -> Result<HashMap<(Uuid, Uuid), V>, D::Error>
    where
        D: Deserializer<'de>,
        V: Deserialize<'de>,
    {
        let string_map = HashMap::<String, V>::deserialize(deserializer)?;
        let mut out = HashMap::with_capacity(string_map.len());
        for (k, v) in string_map {
            let (a_str, b_str) = k
                .split_once(':')
                .ok_or_else(|| D::Error::custom(format!("invalid composite uuid key: {k}")))?;
            let a = Uuid::parse_str(a_str).map_err(D::Error::custom)?;
            let b = Uuid::parse_str(b_str).map_err(D::Error::custom)?;
            out.insert((a, b), v);
        }
        Ok(out)
    }
}

/// In-memory tenant-scoped store ready to be swapped for PostgreSQL/RLS repository
/// and crash-safe serializable to local JSON (`data/state.json`).
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TenantStore {
    #[serde(default)]
    pub tenants: HashMap<Uuid, TenantRecord>,
    #[serde(default)]
    pub users_by_email: HashMap<String, UserRecord>,
    #[serde(default)]
    pub companies: HashMap<Uuid, CompanyRecord>,
    #[serde(default, with = "tuple_uuid_map")]
    pub accounts: HashMap<(Uuid, Uuid), Vec<CompanyAccount>>,
    #[serde(default, with = "tuple_uuid_map")]
    pub document_files: HashMap<(Uuid, Uuid), Vec<DocumentFileRecord>>,
    #[serde(default, with = "tuple_uuid_map")]
    pub documents: HashMap<(Uuid, Uuid), Vec<DocumentRecord>>,
    #[serde(default, with = "tuple_uuid_map")]
    pub extraction_jobs: HashMap<(Uuid, Uuid), Vec<ExtractionJobRecord>>,
    #[serde(default, with = "tuple_uuid_map")]
    pub memory_stores: HashMap<(Uuid, Uuid), MemoryStore>,
    #[serde(default, with = "tuple_uuid_map")]
    pub vouchers: HashMap<(Uuid, Uuid), Vec<JournalEntry>>,
    #[serde(default)]
    pub single_entry_records: HashMap<Uuid, Vec<SingleEntryRecord>>,
    #[serde(default, with = "tuple_uuid_map")]
    pub export_batches: HashMap<(Uuid, Uuid), Vec<ExportBatchRecord>>,
    #[serde(default)]
    pub audit_logs: HashMap<Uuid, Vec<AuditLogEntry>>,
    #[serde(default, with = "tuple_uuid_map")]
    pub vault_entries: HashMap<(Uuid, Uuid), Vec<VaultEntryRecord>>,
    #[serde(default, with = "tuple_uuid_map")]
    pub e_notifications: HashMap<(Uuid, Uuid), Vec<ENotificationRecord>>,
    #[serde(default, with = "tuple_uuid_map")]
    pub opening_balances: HashMap<(Uuid, Uuid), Vec<OpeningBalance>>,
    #[serde(default)]
    pub applications: HashMap<Uuid, MembershipApplication>,
}

impl TenantStore {
    /// Atomically persists the entire tenant store to `path` via a sibling `.tmp` file +
    /// `sync_all()` + rename so a mid-write crash can never corrupt `data/state.json`.
    pub fn save_to_file(&self, path: impl AsRef<Path>) -> Result<(), ApiError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    ApiError::Internal(format!(
                        "failed to create state directory {}: {e}",
                        parent.display()
                    ))
                })?;
            }
        }

        let payload = serde_json::to_vec_pretty(self)
            .map_err(|e| ApiError::Internal(format!("failed to serialize state snapshot: {e}")))?;

        let tmp_name = format!(
            "{}.{}.tmp",
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("state.json"),
            Uuid::new_v4()
        );
        let tmp_path = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.join(tmp_name),
            _ => PathBuf::from(tmp_name),
        };

        let write_result = (|| -> std::io::Result<()> {
            let mut file = std::fs::File::create(&tmp_path)?;
            file.write_all(&payload)?;
            file.sync_all()?;
            Ok(())
        })();

        if let Err(e) = write_result {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(ApiError::Internal(format!(
                "failed to write temp state snapshot {}: {e}",
                tmp_path.display()
            )));
        }

        if let Err(e) = std::fs::rename(&tmp_path, path) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(ApiError::Internal(format!(
                "failed to atomically replace state file {}: {e}",
                path.display()
            )));
        }

        Ok(())
    }

    /// Loads a previously persisted [`TenantStore`] snapshot from `path`.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, ApiError> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|e| {
            ApiError::Internal(format!("failed to read state file {}: {e}", path.display()))
        })?;
        serde_json::from_slice(&bytes).map_err(|e| {
            ApiError::Internal(format!(
                "failed to deserialize state file {}: {e}",
                path.display()
            ))
        })
    }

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
    pub worker_token: String,
    pub tax_params: Arc<TaxParamRegistry>,
    pub rule_engine: Arc<RuleEngine>,
    pub storage: Arc<dyn ObjectStorage>,
    pub store: Arc<RwLock<TenantStore>>,
    pub db: Option<TenantDb>,
    pub state_file: Option<PathBuf>,
}

impl AppState {
    /// Builds an `AppState` seeded with the demo SMMM office (`smmm@ofis.com.tr` / `muhasip2026`,
    /// `PlanTier::Ofis30`) and `InMemoryStorage`.
    pub fn with_demo_seed() -> Self {
        Self::with_demo_seed_and_storage(Arc::new(InMemoryStorage::new()))
    }

    /// Builds a demo-seeded `AppState` backed by a custom [`ObjectStorage`] implementation.
    pub fn with_demo_seed_and_storage(storage: Arc<dyn ObjectStorage>) -> Self {
        let state = Self::from_store_and_storage(TenantStore::default(), storage, None);

        let demo_tenant_id = Uuid::from_u128(0x00000000_0000_4000_8000_000000000001);
        state.register_tenant_with_id(demo_tenant_id, "Demo SMMM Ofisi", PlanTier::Ofis30);
        state.register_user(
            demo_tenant_id,
            "smmm@ofis.com.tr",
            "muhasip2026",
            Role::OfficeOwner,
        );
        state.ensure_platform_admin_seeded();

        state
    }

    /// Ensures the Merdiban PlatformAdmin super-admin account exists (isolated from SMMM offices).
    pub fn ensure_platform_admin_seeded(&self) {
        let admin_email = std::env::var("MERDIBAN_ADMIN_EMAIL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "admin@merdiban.com.tr".to_string())
            .trim()
            .to_ascii_lowercase();
        let admin_password = std::env::var("MERDIBAN_ADMIN_PASSWORD")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "merdibanAdmin2026!".to_string());

        let platform_tenant_id = Uuid::from_u128(0x00000000_0000_4000_8000_000000000099);
        let mut store = self.store.write().expect("tenant store lock poisoned");
        store.tenants.entry(platform_tenant_id).or_insert(TenantRecord {
            id: platform_tenant_id,
            name: "Merdiban Platform Yönetimi".to_string(),
            plan_tier: PlanTier::Kurumsal,
            usage: TenantUsage::default(),
            extra_ocr_credits: 0,
            suspended: false,
        });
        store.users_by_email.entry(admin_email.clone()).or_insert(UserRecord {
            id: Uuid::from_u128(0x00000000_0000_4000_8000_000000000098),
            tenant_id: platform_tenant_id,
            email: admin_email,
            password_hash: hash_password(&admin_password),
            role: Role::PlatformAdmin,
        });
    }

    /// Loads `TenantStore` from `path` if it exists; otherwise seeds the demo SMMM office
    /// and immediately writes the initial crash-safe snapshot to `path`.
    pub fn load_or_seed_from_file(
        path: impl AsRef<Path>,
        storage: Arc<dyn ObjectStorage>,
    ) -> Result<Self, ApiError> {
        let path_buf = path.as_ref().to_path_buf();
        if path_buf.is_file() {
            let store = TenantStore::load_from_file(&path_buf)?;
            let state = Self::from_store_and_storage(store, storage, Some(path_buf));
            state.ensure_platform_admin_seeded();
            Ok(state)
        } else {
            let state = Self::with_demo_seed_and_storage(storage).with_state_file(path_buf);
            state.persist_snapshot()?;
            Ok(state)
        }
    }

    fn from_store_and_storage(
        store: TenantStore,
        storage: Arc<dyn ObjectStorage>,
        state_file: Option<PathBuf>,
    ) -> Self {
        let secret = std::env::var("JWT_SECRET")
            .unwrap_or_else(|_| "muhasip-dev-jwt-secret-change-in-prod".to_string());
        let worker_token = std::env::var("WORKER_TOKEN")
            .unwrap_or_else(|_| "muhasip-dev-worker-token-change-in-prod".to_string());
        let tax_params = Arc::new(load_tax_params_with_fallback());
        let rule_engine = Arc::new(RuleEngine::new(load_nace_rules_with_fallback()));

        Self {
            jwt: JwtService::new(secret),
            worker_token,
            tax_params,
            rule_engine,
            storage,
            store: Arc::new(RwLock::new(store)),
            db: None,
            state_file,
        }
    }

    /// Attaches a PostgreSQL 16 [`TenantDb`] pool to this `AppState`.
    pub fn with_db(mut self, db: TenantDb) -> Self {
        self.db = Some(db);
        self
    }

    /// Configures a local snapshot path (`data/state.json`) for crash-safe persistence.
    pub fn with_state_file(mut self, path: PathBuf) -> Self {
        self.state_file = Some(path);
        self
    }

    /// Persists the current in-memory [`TenantStore`] atomically to `state_file` if configured.
    pub fn persist_snapshot(&self) -> Result<(), ApiError> {
        let Some(path) = &self.state_file else {
            return Ok(());
        };
        let store = self.store.read().expect("tenant store lock poisoned");
        store.save_to_file(path)
    }

    /// Registers a new tenant office and returns its generated UUID.
    pub fn register_tenant(&self, name: impl Into<String>, plan_tier: PlanTier) -> Uuid {
        let id = Uuid::new_v4();
        self.register_tenant_with_id(id, name, plan_tier);
        id
    }

    /// Registers a tenant office with a caller-supplied UUID (used for deterministic demo seeding).
    pub fn register_tenant_with_id(
        &self,
        id: Uuid,
        name: impl Into<String>,
        plan_tier: PlanTier,
    ) {
        let record = TenantRecord {
            id,
            name: name.into(),
            plan_tier,
            usage: TenantUsage::default(),
            extra_ocr_credits: 0,
            suspended: false,
        };
        let mut store = self.store.write().expect("tenant store lock poisoned");
        store.tenants.insert(id, record);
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

    /// Atomically leases the oldest queued or lease-expired extraction job.
    ///
    /// Expired leases (`lease_expires_at < now`) are reclaimed with a fresh `lease_token`
    /// and incremented `attempt_count`, fencing out any previous zombie worker.
    pub fn lease_next_job(&self, worker_id: &str, lease_seconds: u64) -> Option<LeasedJob> {
        let now = Utc::now();
        let clamped_secs = lease_seconds.clamp(1, 3600) as i64;
        let mut store = self.store.write().expect("tenant store lock poisoned");

        // Locate the oldest eligible job (queued or expired lease).
        let mut candidate: Option<((Uuid, Uuid), usize, DateTime<Utc>)> = None;
        for (&key, jobs) in &store.extraction_jobs {
            for (idx, job) in jobs.iter().enumerate() {
                let is_eligible = job.status == "queued"
                    || (job.status == "leased"
                        && job.lease_expires_at.is_some_and(|exp| exp < now));
                if !is_eligible {
                    continue;
                }
                let replace = match candidate {
                    None => true,
                    Some((_, _, best_created)) => job.created_at < best_created,
                };
                if replace {
                    candidate = Some((key, idx, job.created_at));
                }
            }
        }

        let (key, idx, _) = candidate?;
        let lease_token = Uuid::new_v4().to_string();
        let (job_id, company_id, job_type, payload) = {
            let job = &mut store.extraction_jobs.get_mut(&key)?[idx];
            job.status = "leased".to_string();
            job.lease_token = Some(lease_token.clone());
            job.leased_by = Some(worker_id.to_string());
            job.lease_expires_at = Some(now + Duration::seconds(clamped_secs));
            job.attempt_count = job.attempt_count.saturating_add(1);
            (job.id, job.company_id, job.job_type, job.payload.clone())
        };

        let company_nace = store
            .companies
            .get(&company_id)
            .map(|c| c.profile.primary_nace.clone())
            .unwrap_or_default();

        let download_path = format!("/internal/jobs/{job_id}/blob?lease_token={lease_token}");

        Some(LeasedJob {
            job_id,
            lease_token,
            job_type,
            company_nace,
            payload,
            download_path,
        })
    }

    /// Validates that `(job_id, lease_token)` matches an active, unexpired lease and returns
    /// the object storage key for the job's backing file.
    pub fn resolve_leased_blob_key(
        &self,
        job_id: Uuid,
        lease_token: &str,
    ) -> Result<String, ApiError> {
        let now = Utc::now();
        let store = self.store.read().expect("tenant store lock poisoned");

        let job = store
            .extraction_jobs
            .values()
            .flat_map(|jobs| jobs.iter())
            .find(|j| j.id == job_id)
            .ok_or_else(|| ApiError::NotFound(format!("job {job_id} not found")))?;

        let active_lease = job.status == "leased"
            && job.lease_token.as_deref() == Some(lease_token)
            && job.lease_expires_at.is_some_and(|exp| exp >= now);
        if !active_lease {
            return Err(ApiError::Conflict(
                "stale, expired, or invalid lease_token".to_string(),
            ));
        }

        if let Some(storage_key) = job.payload.get("storage_key").and_then(|v| v.as_str()) {
            return Ok(storage_key.to_string());
        }

        // Fallback for jobs (e.g., ClassifyItems) whose payload does not inline storage_key:
        // resolve via DocumentRecord -> DocumentFileRecord.
        let key = (job.tenant_id, job.company_id);
        let file_id = store
            .documents
            .get(&key)
            .and_then(|docs| docs.iter().find(|d| d.id == job.document_id))
            .map(|d| d.file_id)
            .ok_or_else(|| {
                ApiError::NotFound(format!("document {} not found for job {job_id}", job.document_id))
            })?;

        store
            .document_files
            .get(&key)
            .and_then(|files| files.iter().find(|f| f.id == file_id))
            .map(|f| f.storage_key.clone())
            .ok_or_else(|| {
                ApiError::NotFound(format!("backing file {file_id} not found for job {job_id}"))
            })
    }

    /// Completes a leased job if and only if `(job_id, lease_token)` matches the active lease.
    ///
    /// Stale or zombie workers presenting an old/expired `lease_token` receive `409 Conflict`.
    pub fn complete_job(
        &self,
        job_id: Uuid,
        lease_token: &str,
        confidence: Decimal,
        result: Value,
    ) -> Result<CompletedJobSummary, ApiError> {
        let now = Utc::now();
        let mut store = self.store.write().expect("tenant store lock poisoned");

        let (tenant_id, company_id, document_id) = {
            let job = store
                .extraction_jobs
                .values_mut()
                .flat_map(|jobs| jobs.iter_mut())
                .find(|j| j.id == job_id)
                .ok_or_else(|| ApiError::NotFound(format!("job {job_id} not found")))?;

            let active_lease = job.status == "leased"
                && job.lease_token.as_deref() == Some(lease_token)
                && job.lease_expires_at.is_some_and(|exp| exp >= now);
            if !active_lease {
                return Err(ApiError::Conflict(
                    "stale, expired, or invalid lease_token".to_string(),
                ));
            }

            job.status = "completed".to_string();
            job.confidence = Some(confidence);
            job.result = Some(result);
            job.lease_expires_at = None;
            (job.tenant_id, job.company_id, job.document_id)
        };

        if let Some(docs) = store.documents.get_mut(&(tenant_id, company_id)) {
            if let Some(doc) = docs.iter_mut().find(|d| d.id == document_id) {
                doc.status = DocumentStatus::NeedsReview;
            }
        }

        Ok(CompletedJobSummary {
            job_id,
            document_id,
            status: "completed".to_string(),
            document_status: DocumentStatus::NeedsReview,
            confidence,
        })
    }

    /// Completes a leased job with lease-fencing validation and, when `result` parses as an
    /// [`crate::ollama_ocr::ExtractedReceiptJson`] with at least one line, automatically
    /// classifies it and generates a balanced Draft [`JournalEntry`] (or [`SingleEntryRecord`]
    /// for `Isletme`/`SerbestMeslek`), attaching the normalized document and persisting a snapshot.
    pub fn complete_job_and_generate_voucher(
        &self,
        job_id: Uuid,
        lease_token: &str,
        confidence: Decimal,
        result: Value,
    ) -> Result<CompletedJobSummary, ApiError> {
        let extracted_receipts: Vec<crate::ollama_ocr::ExtractedReceiptJson> = match &result {
            Value::String(raw) => crate::ollama_ocr::parse_ollama_receipts_payload(raw)
                .unwrap_or_default(),
            other => {
                if let Ok(env) = serde_json::from_value::<
                    crate::ollama_ocr::ExtractedReceiptsEnvelope,
                >(other.clone())
                {
                    env.receipts
                } else if let Ok(single) = serde_json::from_value::<
                    crate::ollama_ocr::ExtractedReceiptJson,
                >(other.clone())
                {
                    vec![single]
                } else {
                    Vec::new()
                }
            }
        }
        .into_iter()
        .filter(|r| !r.lines.is_empty())
        .collect();

        let summary = self.complete_job(job_id, lease_token, confidence, result)?;

        if extracted_receipts.is_empty() {
            self.persist_snapshot()?;
            return Ok(summary);
        }

        let (tenant_id, company_id, company_profile, memory_snapshot) = {
            let store = self.store.read().expect("tenant store lock poisoned");
            let job = store
                .extraction_jobs
                .values()
                .flat_map(|jobs| jobs.iter())
                .find(|j| j.id == job_id)
                .ok_or_else(|| ApiError::NotFound(format!("job {job_id} not found")))?;
            let key = (job.tenant_id, job.company_id);
            let company = store
                .companies
                .get(&job.company_id)
                .ok_or_else(|| ApiError::NotFound(format!("company {} not found", job.company_id)))?;
            let memory = store
                .memory_stores
                .get(&key)
                .cloned()
                .unwrap_or_else(|| MemoryStore::new(default_mega_vendor_vkns()));
            (job.tenant_id, job.company_id, company.profile.clone(), memory)
        };

        let key = (tenant_id, company_id);
        for (idx, extracted) in extracted_receipts.iter().enumerate() {
            let doc_id = if idx == 0 {
                summary.document_id
            } else {
                Uuid::new_v4()
            };
            let normalized =
                crate::ollama_ocr::extracted_to_normalized_document(doc_id, extracted);
            let tax_params = self
                .tax_params
                .resolve_for_date(normalized.document_date)
                .or_else(|_| {
                    self.tax_params
                        .resolve_for_date(chrono::Utc::now().date_naive())
                })
                .map_err(|e| ApiError::BadRequest(format!("tax parameter lookup failed: {e}")))?;

            let classified_lines = match self.rule_engine.classify(
                &normalized,
                &company_profile,
                tax_params,
                &memory_snapshot,
            ) {
                RuleOutcome::Resolved(lines) => lines,
                RuleOutcome::NeedsAiClassification(_) => normalized
                    .lines
                    .iter()
                    .map(|line| {
                        let is_passenger_kkeg = line.is_passenger_car_related
                            && !company_profile.is_passenger_car_cap_exempt;
                        let (
                            expense_policy,
                            deductible_ratio,
                            kkeg_ratio,
                            emit_memo_950_951,
                            kkeg_account,
                        ) = if is_passenger_kkeg {
                            let kkeg_code = match company_profile.kkeg_policy {
                                KkegExpensePolicy::SubAccount770 => "770.99",
                                KkegExpensePolicy::SubAccount689 => "689.01",
                            };
                            (
                                ExpensePolicy::PassengerCar7030,
                                tax_params.passenger_car_deductible_ratio,
                                tax_params.passenger_car_kkeg_ratio,
                                true,
                                Some(kkeg_code.to_string()),
                            )
                        } else {
                            (
                                ExpensePolicy::FullDeductible,
                                Decimal::ONE,
                                Decimal::ZERO,
                                false,
                                None,
                            )
                        };

                        ClassifiedLine {
                            line_no: line.line_no,
                            description: line.description.clone(),
                            target_account: "770".to_string(),
                            kkeg_account,
                            expense_policy,
                            line_extension_amount: line.line_extension_amount,
                            vat_rate: line.vat_rate,
                            vat_amount: line.vat_amount,
                            tevkifat_ratio: line.tevkifat_ratio,
                            tevkifat_amount: line.tevkifat_amount,
                            vat2_pending_payment: false,
                            emit_memo_950_951,
                            deductible_ratio,
                            kkeg_ratio,
                            confidence,
                        }
                    })
                    .collect(),
            };

            if company_profile.book_type == BookType::Bilanco {
                let voucher = build_tdhp_voucher(
                    &normalized,
                    &classified_lines,
                    &company_profile,
                    normalized.document_date,
                    &CounterpartyAccounts::default(),
                )
                .map_err(|e| {
                    ApiError::BadRequest(format!("auto-voucher generation failed: {e}"))
                })?;

                let mut store = self.store.write().expect("tenant store lock poisoned");
                if idx == 0 {
                    if let Some(docs) = store.documents.get_mut(&key) {
                        if let Some(doc) = docs.iter_mut().find(|d| d.id == summary.document_id) {
                            doc.normalized = Some(normalized);
                        }
                    }
                }
                store.vouchers.entry(key).or_default().push(voucher);
            } else {
                let outcome = build_single_entry_records(
                    &normalized,
                    &classified_lines,
                    &company_profile,
                    normalized.document_date,
                    Some(normalized.document_date),
                )
                .map_err(|e| {
                    ApiError::BadRequest(format!("auto single-entry booking failed: {e}"))
                })?;

                let mut store = self.store.write().expect("tenant store lock poisoned");
                if idx == 0 {
                    if let Some(docs) = store.documents.get_mut(&key) {
                        if let Some(doc) = docs.iter_mut().find(|d| d.id == summary.document_id) {
                            doc.normalized = Some(normalized);
                        }
                    }
                }
                if let SingleEntryOutcome::Booked(records) = outcome {
                    store
                        .single_entry_records
                        .entry(company_id)
                        .or_default()
                        .extend(records);
                }
            }
        }

        self.persist_snapshot()?;
        Ok(summary)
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
