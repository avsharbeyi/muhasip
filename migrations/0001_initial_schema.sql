-- Muhasip v1.4 Initial Multi-Tenant Schema (PostgreSQL 16)
-- Invariants:
--   1. All monetary & tax-rate values use exact NUMERIC (zero FLOAT/DOUBLE PRECISION/REAL).
--   2. Every tenant-scoped table exposes UNIQUE (tenant_id, id).
--   3. Every child FK to a tenant-scoped parent uses composite FOREIGN KEY (tenant_id, <parent_id>)
--      REFERENCES <parent>(tenant_id, id) so PostgreSQL FK checks can never cross tenant boundaries.

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- 1. tenants (Accounting Offices)
CREATE TABLE tenants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    plan_tier TEXT NOT NULL DEFAULT 'ofis_30'
        CHECK (plan_tier IN ('ofis_30', 'ofis_75', 'ofis_150', 'kurumsal')),
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'grace', 'suspended', 'cancelled')),
    cancelled_at TIMESTAMPTZ,
    purge_after TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 2. users (Global identity; scoped to offices via memberships)
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    full_name TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 3. memberships (RBAC binding between users and tenants)
CREATE TABLE memberships (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role TEXT NOT NULL
        CHECK (role IN ('office_owner', 'accountant', 'intern', 'client_readonly')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, user_id)
);

-- 4. companies (Taxpayers / Mükellefler + Accounting Profile)
CREATE TABLE companies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    vkn VARCHAR(10) CHECK (vkn IS NULL OR vkn ~ '^[0-9]{10}$'),
    tckn VARCHAR(11) CHECK (tckn IS NULL OR tckn ~ '^[1-9][0-9]{10}$'),
    sgk_workplace_nos TEXT[] NOT NULL DEFAULT '{}',
    title TEXT NOT NULL,
    tax_office TEXT NOT NULL DEFAULT '',
    book_type TEXT NOT NULL DEFAULT 'bilanco'
        CHECK (book_type IN ('isletme', 'bilanco', 'serbest_meslek')),
    entity_type TEXT NOT NULL DEFAULT 'ltd'
        CHECK (entity_type IN ('sahis', 'ltd', 'as', 'dernek_iktisadi_isletme')),
    primary_nace_code VARCHAR(10) NOT NULL DEFAULT '',
    secondary_nace_codes TEXT[] NOT NULL DEFAULT '{}',
    tax_certificate_doc_id UUID,
    is_edefter_subject BOOLEAN NOT NULL DEFAULT false,
    vat_period TEXT NOT NULL DEFAULT 'monthly'
        CHECK (vat_period IN ('monthly', 'quarterly')),
    fleet_type TEXT NOT NULL DEFAULT 'none'
        CHECK (fleet_type IN ('none', 'passenger_only', 'commercial_only', 'mixed')),
    is_passenger_car_cap_exempt BOOLEAN NOT NULL DEFAULT false,
    kkeg_expense_policy TEXT NOT NULL DEFAULT '689_subaccount'
        CHECK (kkeg_expense_policy IN ('770_subaccount', '689_subaccount')),
    custom_activity_tags TEXT[] NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (vkn IS NOT NULL OR tckn IS NOT NULL),
    UNIQUE (tenant_id, id)
);

CREATE INDEX idx_companies_tenant_vkn ON companies (tenant_id, vkn) WHERE vkn IS NOT NULL;
CREATE INDEX idx_companies_tenant_tckn ON companies (tenant_id, tckn) WHERE tckn IS NOT NULL;

-- 5. company_accounts (Luca-Compatible Sub-Account Chart of Accounts)
CREATE TABLE company_accounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    root_code VARCHAR(3) NOT NULL,
    account_code VARCHAR(64) NOT NULL,
    name TEXT NOT NULL,
    parent_code VARCHAR(64),
    counterparty_vkn VARCHAR(11),
    source TEXT NOT NULL DEFAULT 'luca_import'
        CHECK (source IN ('luca_import', 'luca_default_template', 'auto_allocated')),
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, company_id, account_code),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE
);

CREATE INDEX idx_company_accounts_cari
    ON company_accounts (tenant_id, company_id, root_code, counterparty_vkn)
    WHERE counterparty_vkn IS NOT NULL;

-- 6. fiscal_periods (Monthly Accounting Periods per Taxpayer)
CREATE TABLE fiscal_periods (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    year SMALLINT NOT NULL CHECK (year >= 2000 AND year <= 2100),
    month SMALLINT NOT NULL CHECK (month >= 1 AND month <= 12),
    status TEXT NOT NULL DEFAULT 'open'
        CHECK (status IN ('open', 'review', 'locked', 'exported')),
    locked_at TIMESTAMPTZ,
    locked_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, company_id, year, month),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE
);

-- 7. document_files (Physical Uploaded Files & Archives in MinIO/S3)
CREATE TABLE document_files (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    s3_key TEXT NOT NULL,
    original_filename TEXT NOT NULL,
    mime_type TEXT NOT NULL DEFAULT 'application/octet-stream',
    byte_size BIGINT NOT NULL CHECK (byte_size >= 0),
    sha256_hash VARCHAR(64) NOT NULL,
    parent_archive_id UUID,
    uploaded_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, company_id, sha256_hash),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, parent_archive_id) REFERENCES document_files(tenant_id, id) ON DELETE SET NULL
);

-- 8. documents (Logical Accounting Documents)
CREATE TABLE documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    doc_type TEXT NOT NULL,
    document_date DATE NOT NULL,
    doc_no VARCHAR(64) NOT NULL DEFAULT '',
    counterparty_vkn VARCHAR(11),
    counterparty_name TEXT NOT NULL DEFAULT '',
    currency VARCHAR(3) NOT NULL DEFAULT 'TRY',
    total_amount NUMERIC(18,4) NOT NULL DEFAULT 0,
    direction TEXT NOT NULL
        CHECK (direction IN ('purchase', 'sale', 'purchase_return', 'sale_return')),
    invoice_lifecycle_status TEXT NOT NULL DEFAULT 'active'
        CHECK (invoice_lifecycle_status IN ('active', 'cancelled', 'rejected')),
    payment_method TEXT NOT NULL DEFAULT 'open_account'
        CHECK (payment_method IN ('open_account', 'cash', 'company_card', 'partner_account', 'bank')),
    source_channel TEXT NOT NULL DEFAULT 'manual_upload',
    status TEXT NOT NULL DEFAULT 'uploaded'
        CHECK (status IN (
            'uploaded',
            'queued',
            'processing',
            'needs_password',
            'failed_unreadable',
            'wrong_company_vkn',
            'possible_duplicate',
            'needs_review',
            'approved',
            'exported'
        )),
    ettn VARCHAR(64),
    paper_fingerprint VARCHAR(128),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE
);

CREATE UNIQUE INDEX uq_documents_tenant_company_ettn
    ON documents (tenant_id, company_id, ettn)
    WHERE ettn IS NOT NULL;

CREATE INDEX idx_documents_paper_soft_dup
    ON documents (tenant_id, company_id, counterparty_vkn, document_date, doc_no, total_amount);

ALTER TABLE companies
    ADD CONSTRAINT fk_companies_tax_certificate_doc
    FOREIGN KEY (tenant_id, tax_certificate_doc_id)
    REFERENCES documents(tenant_id, id)
    ON DELETE SET NULL
    DEFERRABLE INITIALLY DEFERRED;

-- 9. document_file_links (M:N Mapping Supporting Multi-File Invoices & Multi-Receipt Scans)
CREATE TABLE document_file_links (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    document_id UUID NOT NULL,
    document_file_id UUID NOT NULL,
    page_range TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, document_id, document_file_id, page_range),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, document_id) REFERENCES documents(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, document_file_id) REFERENCES document_files(tenant_id, id) ON DELETE CASCADE
);

-- 10. extraction_jobs (Lease-Fenced Job Queue; Denormalized s3_key for queue_dispatcher Isolation)
CREATE TABLE extraction_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    document_id UUID,
    document_file_id UUID,
    job_type TEXT NOT NULL
        CHECK (job_type IN ('archive_unpack', 'ocr_extract', 'classify_items')),
    status TEXT NOT NULL DEFAULT 'queued'
        CHECK (status IN ('queued', 'leased', 'completed', 'failed', 'dead_letter')),
    s3_key TEXT,
    payload_json JSONB NOT NULL DEFAULT '{}'::jsonb,
    lease_token UUID,
    lease_expires_at TIMESTAMPTZ,
    attempt_count INTEGER NOT NULL DEFAULT 0 CHECK (attempt_count >= 0),
    max_attempts INTEGER NOT NULL DEFAULT 3 CHECK (max_attempts >= 1),
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, document_id) REFERENCES documents(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, document_file_id) REFERENCES document_files(tenant_id, id) ON DELETE SET NULL
);

CREATE INDEX idx_extraction_jobs_dispatch
    ON extraction_jobs (status, lease_expires_at, created_at)
    WHERE status IN ('queued', 'leased');

-- 11. extracted_payloads (Structured Extraction Output from XML/OCR/VLM Tiers)
CREATE TABLE extracted_payloads (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    document_id UUID NOT NULL,
    extraction_job_id UUID,
    extractor_tier TEXT NOT NULL
        CHECK (extractor_tier IN ('xml_deterministic', 'pdf_text', 'ocr_llm_7b', 'vlm_fallback')),
    model_version TEXT NOT NULL DEFAULT '',
    confidence NUMERIC(5,4) NOT NULL DEFAULT 1.0000
        CHECK (confidence >= 0 AND confidence <= 1),
    raw_payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, document_id) REFERENCES documents(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, extraction_job_id) REFERENCES extraction_jobs(tenant_id, id) ON DELETE SET NULL
);

-- 12. company_classification_memory (Learned Per-Company Account Classification Rules)
CREATE TABLE company_classification_memory (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    direction TEXT NOT NULL
        CHECK (direction IN ('purchase', 'sale', 'purchase_return', 'sale_return')),
    counterparty_vkn VARCHAR(11) NOT NULL,
    match_scope TEXT NOT NULL DEFAULT 'vkn_and_item'
        CHECK (match_scope IN ('vkn_and_item', 'vkn_only')),
    item_pattern TEXT NOT NULL DEFAULT '',
    target_account_code VARCHAR(64) NOT NULL,
    expense_policy TEXT NOT NULL DEFAULT 'full_deductible',
    vat_policy TEXT NOT NULL DEFAULT 'full_deductible',
    hit_count INTEGER NOT NULL DEFAULT 1 CHECK (hit_count >= 0),
    created_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, company_id, direction, counterparty_vkn, match_scope, item_pattern),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE
);

-- 13. journal_entries (VUK md. 215 Compliant Vouchers with Separate Document & Posting Dates)
CREATE TABLE journal_entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    fiscal_period_id UUID NOT NULL,
    source_document_id UUID,
    voucher_type TEXT NOT NULL DEFAULT 'mahsup'
        CHECK (voucher_type IN ('mahsup', 'tahsil', 'tediye', 'acilis', 'kapanis')),
    document_date DATE NOT NULL,
    posting_date DATE NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    approval_status TEXT NOT NULL DEFAULT 'draft'
        CHECK (approval_status IN ('draft', 'approved', 'exported')),
    entry_version INTEGER NOT NULL DEFAULT 1 CHECK (entry_version >= 1),
    reverses_entry_id UUID,
    approved_by UUID REFERENCES users(id),
    approved_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, fiscal_period_id) REFERENCES fiscal_periods(tenant_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (tenant_id, source_document_id) REFERENCES documents(tenant_id, id) ON DELETE SET NULL,
    FOREIGN KEY (tenant_id, reverses_entry_id) REFERENCES journal_entries(tenant_id, id) ON DELETE RESTRICT
);

CREATE INDEX idx_journal_entries_period_status
    ON journal_entries (tenant_id, company_id, fiscal_period_id, approval_status);

-- 14. journal_lines (TRY Legal Ledger Columns + Optional FX Info + Memo Account Marker)
CREATE TABLE journal_lines (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    journal_entry_id UUID NOT NULL,
    line_no INTEGER NOT NULL CHECK (line_no >= 1),
    account_code VARCHAR(64) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    debit_try NUMERIC(18,4) NOT NULL DEFAULT 0,
    credit_try NUMERIC(18,4) NOT NULL DEFAULT 0,
    orig_currency VARCHAR(3) NOT NULL DEFAULT 'TRY',
    orig_amount NUMERIC(18,4),
    fx_rate NUMERIC(18,6),
    is_memo_account BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (debit_try >= 0 AND credit_try >= 0 AND NOT (debit_try > 0 AND credit_try > 0)),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, journal_entry_id, line_no),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, journal_entry_id) REFERENCES journal_entries(tenant_id, id) ON DELETE CASCADE
);

-- 15. fixed_assets (Demirbaş & Passenger Car Cards)
CREATE TABLE fixed_assets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    source_document_id UUID,
    asset_account_code VARCHAR(64) NOT NULL,
    name TEXT NOT NULL,
    acquisition_date DATE NOT NULL,
    cost NUMERIC(18,4) NOT NULL CHECK (cost > 0),
    useful_life_years SMALLINT NOT NULL CHECK (useful_life_years >= 1),
    is_passenger_car BOOLEAN NOT NULL DEFAULT false,
    is_second_hand BOOLEAN NOT NULL DEFAULT false,
    is_pro_rata_first_year BOOLEAN NOT NULL DEFAULT false,
    otv_kdv_election TEXT
        CHECK (otv_kdv_election IS NULL OR otv_kdv_election IN ('expense_up_to_cap', 'capitalize_to_254')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, source_document_id) REFERENCES documents(tenant_id, id) ON DELETE SET NULL
);

-- 16. depreciation_schedules (Monthly Deductible + KKEG Depreciation Schedule)
CREATE TABLE depreciation_schedules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    fixed_asset_id UUID NOT NULL,
    fiscal_year SMALLINT NOT NULL CHECK (fiscal_year >= 2000 AND fiscal_year <= 2100),
    fiscal_month SMALLINT NOT NULL CHECK (fiscal_month >= 1 AND fiscal_month <= 12),
    deductible_amount NUMERIC(18,4) NOT NULL DEFAULT 0 CHECK (deductible_amount >= 0),
    kkeg_amount NUMERIC(18,4) NOT NULL DEFAULT 0 CHECK (kkeg_amount >= 0),
    journal_entry_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, fixed_asset_id, fiscal_year, fiscal_month),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, fixed_asset_id) REFERENCES fixed_assets(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, journal_entry_id) REFERENCES journal_entries(tenant_id, id) ON DELETE SET NULL
);

-- 17. export_batches (Versioned Luca / GİB Export Packages)
CREATE TABLE export_batches (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID NOT NULL,
    fiscal_period_id UUID NOT NULL,
    target_format TEXT NOT NULL DEFAULT 'luca_xlsx'
        CHECK (target_format IN ('luca_xlsx', 'luca_csv', 'gib_edefter')),
    batch_version INTEGER NOT NULL DEFAULT 1 CHECK (batch_version >= 1),
    is_reexport BOOLEAN NOT NULL DEFAULT false,
    parent_batch_id UUID,
    s3_key TEXT,
    exported_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, fiscal_period_id) REFERENCES fiscal_periods(tenant_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (tenant_id, parent_batch_id) REFERENCES export_batches(tenant_id, id) ON DELETE RESTRICT
);

-- 18. export_batch_entries (Delta Export Tracking: Batch <-> Journal Entry Version)
CREATE TABLE export_batch_entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    export_batch_id UUID NOT NULL,
    journal_entry_id UUID NOT NULL,
    entry_version INTEGER NOT NULL CHECK (entry_version >= 1),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    UNIQUE (tenant_id, export_batch_id, journal_entry_id, entry_version),
    FOREIGN KEY (tenant_id, export_batch_id) REFERENCES export_batches(tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, journal_entry_id) REFERENCES journal_entries(tenant_id, id) ON DELETE RESTRICT
);

-- 19. audit_logs (Append-Only Non-PII Audit Trail: Opaque UUIDs & Field Diffs Only)
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    company_id UUID,
    actor_user_id UUID REFERENCES users(id),
    action TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,
    field_diffs JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    FOREIGN KEY (tenant_id, company_id) REFERENCES companies(tenant_id, id) ON DELETE SET NULL
);

CREATE INDEX idx_audit_logs_tenant_entity
    ON audit_logs (tenant_id, entity_type, entity_id, created_at DESC);
