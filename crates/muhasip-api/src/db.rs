use std::time::Duration;

use muhasip_domain::{
    BookType, CompanyProfile, EntityType, FleetType, KkegExpensePolicy, Tckn, Vkn,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, Row, Transaction};
use thiserror::Error;
use uuid::Uuid;

use crate::state::CompanyRecord;

/// Errors returned by the PostgreSQL 16 RLS database layer.
#[derive(Debug, Error)]
pub enum DbError {
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("invalid database row data: {0}")]
    InvalidData(String),
}

/// Lease payload returned directly by PostgreSQL `extraction_jobs` via `FOR UPDATE SKIP LOCKED`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PgLeasedJob {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub company_id: Uuid,
    pub document_id: Option<Uuid>,
    pub job_type: String,
    pub s3_key: Option<String>,
    pub payload_json: Value,
    pub lease_token: Uuid,
}

/// Dual-pool PostgreSQL 16 repository enforcing fail-closed Row-Level Security (RLS).
///
/// - `app_pool` connects as `muhasip_app` (`NOBYPASSRLS`) and sets
///   `app.current_tenant_id` via `SELECT set_config('app.current_tenant_id', $1, true)`
///   inside every tenant transaction.
/// - `dispatcher_pool` connects as `queue_dispatcher` (restricted strictly to
///   `SELECT`/`UPDATE` on `extraction_jobs`) for cross-tenant `FOR UPDATE SKIP LOCKED`
///   worker job leasing.
#[derive(Clone, Debug)]
pub struct TenantDb {
    app_pool: PgPool,
    dispatcher_pool: PgPool,
}

impl TenantDb {
    /// Fail-closed transaction-local RLS context setter.
    ///
    /// Uses `set_config(..., true)` (is_local = true) so the tenant ID is bound strictly
    /// to the current transaction and automatically reset on commit/rollback.
    pub const TENANT_RLS_SQL: &'static str =
        "SELECT set_config('app.current_tenant_id', $1, true)";

    /// Atomic lease-fenced job dequeue query executed on `dispatcher_pool` (`queue_dispatcher`).
    ///
    /// Reclaims both `queued` jobs and expired `leased` jobs (`lease_expires_at < now()`)
    /// using `FOR UPDATE SKIP LOCKED` to guarantee zero double-dispatch under concurrency.
    pub const JOB_LEASE_SQL: &'static str = r#"
WITH candidate AS (
    SELECT id
    FROM extraction_jobs
    WHERE (status = 'queued'
       OR (status = 'leased' AND lease_expires_at < now()))
      AND attempt_count < 5
    ORDER BY created_at ASC
    LIMIT 1
    FOR UPDATE SKIP LOCKED
)
UPDATE extraction_jobs j
SET status = 'leased',
    lease_token = $1,
    lease_expires_at = now() + ($2::bigint * interval '1 second'),
    attempt_count = attempt_count + 1,
    payload_json = j.payload_json || jsonb_build_object('leased_by', $3::text),
    updated_at = now()
FROM candidate
WHERE j.id = candidate.id
RETURNING j.id, j.tenant_id, j.company_id, j.document_id, j.job_type, j.s3_key, j.payload_json, j.lease_token
"#;

    /// Connects both `app_pool` (`DATABASE_URL`, `muhasip_app`) and
    /// `dispatcher_pool` (`DISPATCHER_DATABASE_URL`, `queue_dispatcher`).
    pub async fn connect(app_url: &str, dispatcher_url: &str) -> Result<Self, DbError> {
        let app_pool = PgPoolOptions::new()
            .max_connections(16)
            .acquire_timeout(Duration::from_secs(10))
            .connect(app_url)
            .await?;

        let dispatcher_pool = PgPoolOptions::new()
            .max_connections(8)
            .acquire_timeout(Duration::from_secs(10))
            .connect(dispatcher_url)
            .await?;

        Ok(Self {
            app_pool,
            dispatcher_pool,
        })
    }

    /// Returns a reference to the tenant-scoped `muhasip_app` connection pool.
    pub fn app_pool(&self) -> &PgPool {
        &self.app_pool
    }

    /// Returns a reference to the `queue_dispatcher` connection pool.
    pub fn dispatcher_pool(&self) -> &PgPool {
        &self.dispatcher_pool
    }

    /// Verifies database connectivity on both pools.
    pub async fn health_check(&self) -> Result<(), DbError> {
        sqlx::query("SELECT 1").execute(&self.app_pool).await?;
        sqlx::query("SELECT 1")
            .execute(&self.dispatcher_pool)
            .await?;
        Ok(())
    }

    /// Begins a PostgreSQL transaction on `app_pool` and binds `app.current_tenant_id`
    /// transaction-locally via `SELECT set_config('app.current_tenant_id', $1, true)`.
    pub async fn begin_tenant_tx(
        &self,
        tenant_id: Uuid,
    ) -> Result<Transaction<'_, Postgres>, DbError> {
        let mut tx = self.app_pool.begin().await?;
        sqlx::query(Self::TENANT_RLS_SQL)
            .bind(tenant_id.to_string())
            .execute(&mut *tx)
            .await?;
        Ok(tx)
    }

    /// Inserts or updates a taxpayer company inside an RLS-scoped tenant transaction.
    pub async fn upsert_company(&self, company: &CompanyRecord) -> Result<(), DbError> {
        let mut tx = self.begin_tenant_tx(company.tenant_id).await?;

        let vkn = company.profile.vkn.as_ref().map(Vkn::as_str);
        let tckn = company.profile.tckn.as_ref().map(Tckn::as_str);

        sqlx::query(
            r#"
            INSERT INTO companies (
                id,
                tenant_id,
                vkn,
                tckn,
                sgk_workplace_nos,
                title,
                tax_office,
                book_type,
                entity_type,
                primary_nace_code,
                secondary_nace_codes,
                is_edefter_subject,
                fleet_type,
                is_passenger_car_cap_exempt,
                kkeg_expense_policy
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            ON CONFLICT (id) DO UPDATE SET
                vkn = EXCLUDED.vkn,
                tckn = EXCLUDED.tckn,
                sgk_workplace_nos = EXCLUDED.sgk_workplace_nos,
                title = EXCLUDED.title,
                tax_office = EXCLUDED.tax_office,
                book_type = EXCLUDED.book_type,
                entity_type = EXCLUDED.entity_type,
                primary_nace_code = EXCLUDED.primary_nace_code,
                secondary_nace_codes = EXCLUDED.secondary_nace_codes,
                is_edefter_subject = EXCLUDED.is_edefter_subject,
                fleet_type = EXCLUDED.fleet_type,
                is_passenger_car_cap_exempt = EXCLUDED.is_passenger_car_cap_exempt,
                kkeg_expense_policy = EXCLUDED.kkeg_expense_policy,
                updated_at = now()
            "#,
        )
        .bind(company.id)
        .bind(company.tenant_id)
        .bind(vkn)
        .bind(tckn)
        .bind(&company.profile.sgk_workplace_nos)
        .bind(&company.title)
        .bind(&company.tax_office)
        .bind(book_type_to_str(company.profile.book_type))
        .bind(entity_type_to_str(company.profile.entity_type))
        .bind(&company.profile.primary_nace)
        .bind(&company.profile.secondary_naces)
        .bind(company.profile.is_edefter_subject)
        .bind(fleet_type_to_str(company.profile.fleet_type))
        .bind(company.profile.is_passenger_car_cap_exempt)
        .bind(kkeg_policy_to_str(company.profile.kkeg_policy))
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Lists all companies visible to `tenant_id` under PostgreSQL FORCE ROW LEVEL SECURITY.
    pub async fn list_companies(&self, tenant_id: Uuid) -> Result<Vec<CompanyRecord>, DbError> {
        let mut tx = self.begin_tenant_tx(tenant_id).await?;

        let rows = sqlx::query(
            r#"
            SELECT
                id,
                tenant_id,
                vkn,
                tckn,
                sgk_workplace_nos,
                title,
                tax_office,
                book_type,
                entity_type,
                primary_nace_code,
                secondary_nace_codes,
                is_edefter_subject,
                fleet_type,
                is_passenger_car_cap_exempt,
                kkeg_expense_policy
            FROM companies
            ORDER BY created_at ASC
            "#,
        )
        .fetch_all(&mut *tx)
        .await?;

        tx.commit().await?;

        let mut companies = Vec::with_capacity(rows.len());
        for row in rows {
            let vkn_opt: Option<String> = row.try_get("vkn")?;
            let tckn_opt: Option<String> = row.try_get("tckn")?;
            let vkn = match vkn_opt {
                Some(v) => Some(Vkn::parse(&v).map_err(|e| DbError::InvalidData(e.to_string()))?),
                None => None,
            };
            let tckn = match tckn_opt {
                Some(t) => Some(Tckn::parse(&t).map_err(|e| DbError::InvalidData(e.to_string()))?),
                None => None,
            };

            let book_type_str: String = row.try_get("book_type")?;
            let entity_type_str: String = row.try_get("entity_type")?;
            let fleet_type_str: String = row.try_get("fleet_type")?;
            let kkeg_policy_str: String = row.try_get("kkeg_expense_policy")?;

            companies.push(CompanyRecord {
                id: row.try_get("id")?,
                tenant_id: row.try_get("tenant_id")?,
                title: row.try_get("title")?,
                tax_office: row.try_get("tax_office")?,
                tax_year: None,
                profile: CompanyProfile {
                    vkn,
                    tckn,
                    sgk_workplace_nos: row.try_get("sgk_workplace_nos")?,
                    primary_nace: row.try_get("primary_nace_code")?,
                    secondary_naces: row.try_get("secondary_nace_codes")?,
                    book_type: str_to_book_type(&book_type_str)?,
                    entity_type: str_to_entity_type(&entity_type_str)?,
                    is_edefter_subject: row.try_get("is_edefter_subject")?,
                    fleet_type: str_to_fleet_type(&fleet_type_str)?,
                    is_passenger_car_cap_exempt: row.try_get("is_passenger_car_cap_exempt")?,
                    kkeg_policy: str_to_kkeg_policy(&kkeg_policy_str)?,
                },
            });
        }

        Ok(companies)
    }

    /// Atomically leases the next eligible `extraction_jobs` row via `dispatcher_pool`
    /// using `FOR UPDATE SKIP LOCKED`.
    pub async fn lease_next_job_pg(
        &self,
        worker_id: &str,
        lease_seconds: u64,
    ) -> Result<Option<PgLeasedJob>, DbError> {
        let lease_token = Uuid::new_v4();
        let clamped_secs = lease_seconds.clamp(1, 3600) as i64;

        let row = sqlx::query(Self::JOB_LEASE_SQL)
            .bind(lease_token)
            .bind(clamped_secs)
            .bind(worker_id)
            .fetch_optional(&self.dispatcher_pool)
            .await?;

        match row {
            None => Ok(None),
            Some(row) => Ok(Some(PgLeasedJob {
                id: row.try_get("id")?,
                tenant_id: row.try_get("tenant_id")?,
                company_id: row.try_get("company_id")?,
                document_id: row.try_get("document_id")?,
                job_type: row.try_get("job_type")?,
                s3_key: row.try_get("s3_key")?,
                payload_json: row.try_get("payload_json")?,
                lease_token: row.try_get("lease_token")?,
            })),
        }
    }
}

fn book_type_to_str(bt: BookType) -> &'static str {
    match bt {
        BookType::Bilanco => "bilanco",
        BookType::Isletme => "isletme",
        BookType::SerbestMeslek => "serbest_meslek",
    }
}

fn str_to_book_type(s: &str) -> Result<BookType, DbError> {
    match s {
        "bilanco" => Ok(BookType::Bilanco),
        "isletme" => Ok(BookType::Isletme),
        "serbest_meslek" => Ok(BookType::SerbestMeslek),
        other => Err(DbError::InvalidData(format!("unknown book_type: {other}"))),
    }
}

fn entity_type_to_str(et: EntityType) -> &'static str {
    match et {
        EntityType::Sahis => "sahis",
        EntityType::Ltd => "ltd",
        EntityType::As => "as",
        EntityType::DernekIktisadiIsletme => "dernek_iktisadi_isletme",
    }
}

fn str_to_entity_type(s: &str) -> Result<EntityType, DbError> {
    match s {
        "sahis" => Ok(EntityType::Sahis),
        "ltd" => Ok(EntityType::Ltd),
        "as" => Ok(EntityType::As),
        "dernek_iktisadi_isletme" => Ok(EntityType::DernekIktisadiIsletme),
        other => Err(DbError::InvalidData(format!(
            "unknown entity_type: {other}"
        ))),
    }
}

fn fleet_type_to_str(ft: FleetType) -> &'static str {
    match ft {
        FleetType::None => "none",
        FleetType::PassengerOnly => "passenger_only",
        FleetType::CommercialOnly => "commercial_only",
        FleetType::Mixed => "mixed",
    }
}

fn str_to_fleet_type(s: &str) -> Result<FleetType, DbError> {
    match s {
        "none" => Ok(FleetType::None),
        "passenger_only" => Ok(FleetType::PassengerOnly),
        "commercial_only" => Ok(FleetType::CommercialOnly),
        "mixed" => Ok(FleetType::Mixed),
        other => Err(DbError::InvalidData(format!("unknown fleet_type: {other}"))),
    }
}

fn kkeg_policy_to_str(kp: KkegExpensePolicy) -> &'static str {
    match kp {
        KkegExpensePolicy::SubAccount770 => "770_subaccount",
        KkegExpensePolicy::SubAccount689 => "689_subaccount",
    }
}

fn str_to_kkeg_policy(s: &str) -> Result<KkegExpensePolicy, DbError> {
    match s {
        "770_subaccount" => Ok(KkegExpensePolicy::SubAccount770),
        "689_subaccount" => Ok(KkegExpensePolicy::SubAccount689),
        other => Err(DbError::InvalidData(format!(
            "unknown kkeg_expense_policy: {other}"
        ))),
    }
}
