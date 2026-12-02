use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn read_repo_file(rel: &str) -> String {
    let path = repo_root().join(rel);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e))
}

fn strip_sql_comments_and_strings(sql: &str) -> String {
    let without_comments: String = sql
        .lines()
        .map(|line| match line.find("--") {
            Some(idx) => &line[..idx],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n");

    let mut out = String::with_capacity(without_comments.len());
    let mut in_single_quote = false;
    for ch in without_comments.chars() {
        if ch == '\'' {
            in_single_quote = !in_single_quote;
            out.push(' ');
        } else if !in_single_quote {
            out.push(ch);
        }
    }
    out
}

const ALL_19_TABLES: [&str; 19] = [
    "tenants",
    "users",
    "memberships",
    "companies",
    "company_accounts",
    "fiscal_periods",
    "document_files",
    "documents",
    "document_file_links",
    "extraction_jobs",
    "extracted_payloads",
    "company_classification_memory",
    "journal_entries",
    "journal_lines",
    "fixed_assets",
    "depreciation_schedules",
    "export_batches",
    "export_batch_entries",
    "audit_logs",
];

const TENANT_SCOPED_TABLES: [&str; 17] = [
    "memberships",
    "companies",
    "company_accounts",
    "fiscal_periods",
    "document_files",
    "documents",
    "document_file_links",
    "extraction_jobs",
    "extracted_payloads",
    "company_classification_memory",
    "journal_entries",
    "journal_lines",
    "fixed_assets",
    "depreciation_schedules",
    "export_batches",
    "export_batch_entries",
    "audit_logs",
];

#[test]
fn initial_schema_declares_all_19_tables_and_money_precision_invariants() {
    let sql = read_repo_file("migrations/0001_initial_schema.sql");
    let sql_code_upper = strip_sql_comments_and_strings(&sql).to_uppercase();

    for table in ALL_19_TABLES {
        let needle = format!("CREATE TABLE {}", table);
        let needle_if_not_exists = format!("CREATE TABLE IF NOT EXISTS {}", table);
        assert!(
            sql.contains(&needle) || sql.contains(&needle_if_not_exists),
            "0001_initial_schema.sql missing table `{}`",
            table
        );
    }

    // Zero floating-point types allowed for money/tax data
    for forbidden in ["DOUBLE PRECISION", " FLOAT", "FLOAT(", " REAL ", "REAL,"] {
        assert!(
            !sql_code_upper.contains(forbidden),
            "0001_initial_schema.sql must not contain floating-point type `{}`",
            forbidden.trim()
        );
    }

    // Exact NUMERIC(18,4) on journal_lines debit_try / credit_try
    assert!(
        sql_code_upper.contains("NUMERIC(18,4)") || sql_code_upper.contains("NUMERIC(18, 4)"),
        "0001_initial_schema.sql must use NUMERIC(18,4) for monetary columns"
    );

    // Mandatory v1.4 columns & constraints
    for required in [
        "vkn",
        "tckn",
        "sgk_workplace_nos",
        "is_edefter_subject",
        "fleet_type",
        "is_passenger_car_cap_exempt",
        "kkeg_expense_policy",
        "UNIQUE (tenant_id, company_id, account_code)",
        "UNIQUE (tenant_id, company_id, sha256_hash)",
        "WHERE ettn IS NOT NULL",
        "invoice_lifecycle_status",
        "payment_method",
        "page_range",
        "archive_unpack",
        "ocr_extract",
        "classify_items",
        "lease_token",
        "lease_expires_at",
        "attempt_count",
        "match_scope",
        "item_pattern",
        "document_date",
        "posting_date",
        "fiscal_period_id",
        "approval_status",
        "entry_version",
        "reverses_entry_id",
        "debit_try",
        "credit_try",
        "orig_currency",
        "orig_amount",
        "fx_rate",
        "is_memo_account",
        "CHECK (debit_try >= 0 AND credit_try >= 0 AND NOT (debit_try > 0 AND credit_try > 0))",
    ] {
        assert!(
            sql.contains(required),
            "0001_initial_schema.sql missing required clause/column: `{}`",
            required
        );
    }
}

#[test]
fn initial_schema_enforces_composite_tenant_foreign_keys() {
    let sql = read_repo_file("migrations/0001_initial_schema.sql");

    // Every tenant-scoped parent table must expose UNIQUE (tenant_id, id)
    let unique_count = sql.matches("UNIQUE (tenant_id, id)").count();
    assert!(
        unique_count >= TENANT_SCOPED_TABLES.len(),
        "Expected at least {} `UNIQUE (tenant_id, id)` constraints, found {}",
        TENANT_SCOPED_TABLES.len(),
        unique_count
    );

    // Every child FK to a tenant-scoped parent must be composite (tenant_id, <fk>)
    let tenant_parents = [
        "companies",
        "fiscal_periods",
        "document_files",
        "documents",
        "extraction_jobs",
        "journal_entries",
        "fixed_assets",
        "export_batches",
    ];
    for parent in tenant_parents {
        let bad_single_fk = format!("REFERENCES {}(id)", parent);
        assert!(
            !sql.contains(&bad_single_fk),
            "Found non-composite FK `{}` — must use composite `FOREIGN KEY (tenant_id, ...) REFERENCES {}(tenant_id, id)`",
            bad_single_fk,
            parent
        );
        let good_composite_fk = format!("REFERENCES {}(tenant_id, id)", parent);
        assert!(
            sql.contains(&good_composite_fk),
            "Expected at least one composite FK `{}`",
            good_composite_fk
        );
    }
}

#[test]
fn rls_and_triggers_enforce_fail_closed_isolation_roles_and_immutability() {
    let sql = read_repo_file("migrations/0002_rls_and_triggers.sql");
    let sql_upper = strip_sql_comments_and_strings(&sql).to_uppercase();

    // Zero floating-point types
    for forbidden in ["DOUBLE PRECISION", " FLOAT", "FLOAT(", " REAL ", "REAL,"] {
        assert!(
            !sql_upper.contains(forbidden),
            "0002_rls_and_triggers.sql must not contain floating-point type `{}`",
            forbidden.trim()
        );
    }

    // Roles: muhasip_app (NOBYPASSRLS) and queue_dispatcher (extraction_jobs only)
    assert!(sql.contains("muhasip_app"), "missing muhasip_app role");
    assert!(sql_upper.contains("NOBYPASSRLS"), "muhasip_app must be NOBYPASSRLS");
    assert!(sql.contains("queue_dispatcher"), "missing queue_dispatcher role");
    assert!(
        sql.contains("IF NOT EXISTS"),
        "role creation must be idempotent with IF NOT EXISTS"
    );
    assert!(
        sql.contains("ON extraction_jobs TO queue_dispatcher"),
        "queue_dispatcher must be granted access on extraction_jobs"
    );
    assert!(
        !sql.contains("ON documents TO queue_dispatcher")
            && !sql.contains("ON journal_entries TO queue_dispatcher")
            && !sql.contains("ON companies TO queue_dispatcher"),
        "queue_dispatcher must ONLY access extraction_jobs"
    );

    // Fail-closed RLS policy expression
    let fail_closed = "tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid";
    let policy_count = sql.matches(fail_closed).count();
    assert!(
        policy_count >= TENANT_SCOPED_TABLES.len(),
        "Expected fail-closed RLS policy on all {} tenant-scoped tables, found {}",
        TENANT_SCOPED_TABLES.len(),
        policy_count
    );

    for table in TENANT_SCOPED_TABLES {
        let enable_stmt = format!("ALTER TABLE {} ENABLE ROW LEVEL SECURITY;", table);
        let force_stmt = format!("ALTER TABLE {} FORCE ROW LEVEL SECURITY;", table);
        assert!(
            sql.contains(&enable_stmt),
            "0002_rls_and_triggers.sql missing `{}`",
            enable_stmt
        );
        assert!(
            sql.contains(&force_stmt),
            "0002_rls_and_triggers.sql missing `{}`",
            force_stmt
        );
    }

    // Deferrable constraint triggers for real/memo balance & ledger immutability
    assert!(
        sql_upper.contains("CONSTRAINT TRIGGER")
            && sql_upper.contains("DEFERRABLE INITIALLY DEFERRED"),
        "must define DEFERRABLE INITIALLY DEFERRED CONSTRAINT TRIGGER for journal balance"
    );
    assert!(
        sql.contains("is_memo_account = false") || sql.contains("is_memo_account = FALSE"),
        "balance trigger must check real accounts (is_memo_account = false) separately"
    );
    assert!(
        sql.contains("is_memo_account = true") || sql.contains("is_memo_account = TRUE"),
        "balance trigger must check memo accounts (is_memo_account = true) separately"
    );
    assert!(
        sql.contains("approval_status IN ('approved', 'exported')"),
        "triggers must guard approved/exported entries"
    );
    assert!(
        sql.contains("locked"),
        "triggers must guard locked fiscal periods against mutations and reopening"
    );
}

#[test]
fn docker_compose_and_env_example_are_100_percent_self_hosted() {
    let compose = read_repo_file("docker-compose.yml");
    let env_example = read_repo_file(".env.example");

    for required in [
        "postgres:16-alpine",
        "minio/minio",
        "minio/mc",
        "minio-init:",
        "muhasip-api",
        "worker-ai",
        "profiles:",
        "gpu",
        "MUHASIP_APP_PASSWORD",
        "QUEUE_DISPATCHER_PASSWORD",
        "03-set-role-passwords.sh",
        "VAULT_MASTER_KEY",
        "WORKER_TOKEN",
        "VLLM_TEXT_BASE_URL",
        "VLLM_VISION_BASE_URL",
        "VLLM_TEXT_MODEL",
        "VLLM_VISION_MODEL",
        "POLL_INTERVAL_SECONDS",
        "127.0.0.1:",
    ] {
        assert!(
            compose.contains(required),
            "docker-compose.yml missing required entry: `{}`",
            required
        );
    }
    assert!(
        !compose.contains("INTERNAL_WORKER_TOKEN"),
        "docker-compose.yml must use WORKER_TOKEN (not INTERNAL_WORKER_TOKEN)"
    );

    let role_pw_bytes = fs::read(repo_root().join("migrations/0003_set_role_passwords.sh"))
        .expect("failed to read migrations/0003_set_role_passwords.sh bytes");
    assert!(
        !role_pw_bytes.contains(&b'\r'),
        "migrations/0003_set_role_passwords.sh must use strict LF line endings (zero \\r bytes)"
    );
    let gitattributes = read_repo_file(".gitattributes");
    assert!(
        gitattributes.contains("*.sh text eol=lf"),
        ".gitattributes must enforce LF line endings for shell scripts"
    );

    let role_pw_script = read_repo_file("migrations/0003_set_role_passwords.sh");
    for required in [
        "ALTER ROLE muhasip_app WITH PASSWORD",
        "ALTER ROLE queue_dispatcher WITH PASSWORD",
        "MUHASIP_APP_PASSWORD",
        "QUEUE_DISPATCHER_PASSWORD",
        "psql -v",
    ] {
        assert!(
            role_pw_script.contains(required),
            "migrations/0003_set_role_passwords.sh missing required clause: `{}`",
            required
        );
    }

    let compose_lower = compose.to_lowercase();
    for forbidden in ["amazonaws.com", "openai.com", "anthropic.com", "googleapis.com", "azure.com"] {
        assert!(
            !compose_lower.contains(forbidden),
            "docker-compose.yml must be 100% self-hosted (found `{}`)",
            forbidden
        );
    }

    for env_key in [
        "POSTGRES_DB=",
        "POSTGRES_USER=",
        "POSTGRES_PASSWORD=",
        "DATABASE_URL=",
        "MINIO_ROOT_USER=",
        "MINIO_ROOT_PASSWORD=",
        "S3_ENDPOINT=",
        "JWT_SECRET=",
        "VAULT_MASTER_KEY=",
        "WORKER_TOKEN=",
    ] {
        assert!(
            env_example.contains(env_key),
            ".env.example missing required key: `{}`",
            env_key
        );
    }
    assert!(
        !env_example.contains("INTERNAL_WORKER_TOKEN"),
        ".env.example must use WORKER_TOKEN (not INTERNAL_WORKER_TOKEN)"
    );
}
