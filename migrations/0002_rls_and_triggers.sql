-- Muhasip v1.4 Fail-Closed Row-Level Security, Least-Privilege Roles & Ledger Immutability Triggers
-- Invariants:
--   1. `muhasip_app` has NOBYPASSRLS; `queue_dispatcher` has SELECT/UPDATE ONLY on `extraction_jobs`.
--   2. Every tenant-scoped table has ENABLE + FORCE ROW LEVEL SECURITY with fail-closed policy:
--      `tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid`.
--   3. DEFERRABLE INITIALLY DEFERRED CONSTRAINT TRIGGER validates real (`is_memo_account = false`,
--      SUM > 0) and memo (`is_memo_account = true`) debit/credit balance separately for approved/exported entries.
--   4. Immutability triggers block mutations on `journal_lines` when parent entry is approved/exported
--      or parent `fiscal_periods.status = 'locked'`, and block reopening in locked periods.

-- ============================================================================
-- 1. Least-Privilege Database Roles (Idempotent)
-- ============================================================================

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'muhasip_app') THEN
        CREATE ROLE muhasip_app LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT NOBYPASSRLS;
    ELSE
        ALTER ROLE muhasip_app NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT NOBYPASSRLS;
    END IF;

    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'queue_dispatcher') THEN
        CREATE ROLE queue_dispatcher LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT NOBYPASSRLS;
    ELSE
        ALTER ROLE queue_dispatcher NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT NOBYPASSRLS;
    END IF;
END
$$;

-- Application role grants (all tables; tenant isolation enforced via FORCE RLS)
GRANT USAGE ON SCHEMA public TO muhasip_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO muhasip_app;
REVOKE UPDATE, DELETE ON audit_logs FROM muhasip_app;

-- Queue dispatcher role grants: strictly restricted to extraction_jobs ONLY
REVOKE ALL ON SCHEMA public FROM queue_dispatcher;
REVOKE ALL ON ALL TABLES IN SCHEMA public FROM queue_dispatcher;
GRANT USAGE ON SCHEMA public TO queue_dispatcher;
GRANT SELECT, UPDATE ON extraction_jobs TO queue_dispatcher;

-- ============================================================================
-- 2. Fail-Closed Row-Level Security on ALL 17 Tenant-Scoped Tables
-- ============================================================================

-- memberships
ALTER TABLE memberships ENABLE ROW LEVEL SECURITY;
ALTER TABLE memberships FORCE ROW LEVEL SECURITY;
CREATE POLICY memberships_tenant_isolation ON memberships
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- companies
ALTER TABLE companies ENABLE ROW LEVEL SECURITY;
ALTER TABLE companies FORCE ROW LEVEL SECURITY;
CREATE POLICY companies_tenant_isolation ON companies
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- company_accounts
ALTER TABLE company_accounts ENABLE ROW LEVEL SECURITY;
ALTER TABLE company_accounts FORCE ROW LEVEL SECURITY;
CREATE POLICY company_accounts_tenant_isolation ON company_accounts
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- fiscal_periods
ALTER TABLE fiscal_periods ENABLE ROW LEVEL SECURITY;
ALTER TABLE fiscal_periods FORCE ROW LEVEL SECURITY;
CREATE POLICY fiscal_periods_tenant_isolation ON fiscal_periods
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- document_files
ALTER TABLE document_files ENABLE ROW LEVEL SECURITY;
ALTER TABLE document_files FORCE ROW LEVEL SECURITY;
CREATE POLICY document_files_tenant_isolation ON document_files
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- documents
ALTER TABLE documents ENABLE ROW LEVEL SECURITY;
ALTER TABLE documents FORCE ROW LEVEL SECURITY;
CREATE POLICY documents_tenant_isolation ON documents
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- document_file_links
ALTER TABLE document_file_links ENABLE ROW LEVEL SECURITY;
ALTER TABLE document_file_links FORCE ROW LEVEL SECURITY;
CREATE POLICY document_file_links_tenant_isolation ON document_file_links
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- extraction_jobs (tenant isolation + scoped lease policy for queue_dispatcher)
ALTER TABLE extraction_jobs ENABLE ROW LEVEL SECURITY;
ALTER TABLE extraction_jobs FORCE ROW LEVEL SECURITY;
CREATE POLICY extraction_jobs_tenant_isolation ON extraction_jobs
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);
CREATE POLICY extraction_jobs_queue_dispatcher ON extraction_jobs
    FOR ALL
    TO queue_dispatcher
    USING (true)
    WITH CHECK (true);

-- extracted_payloads
ALTER TABLE extracted_payloads ENABLE ROW LEVEL SECURITY;
ALTER TABLE extracted_payloads FORCE ROW LEVEL SECURITY;
CREATE POLICY extracted_payloads_tenant_isolation ON extracted_payloads
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- company_classification_memory
ALTER TABLE company_classification_memory ENABLE ROW LEVEL SECURITY;
ALTER TABLE company_classification_memory FORCE ROW LEVEL SECURITY;
CREATE POLICY company_classification_memory_tenant_isolation ON company_classification_memory
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- journal_entries
ALTER TABLE journal_entries ENABLE ROW LEVEL SECURITY;
ALTER TABLE journal_entries FORCE ROW LEVEL SECURITY;
CREATE POLICY journal_entries_tenant_isolation ON journal_entries
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- journal_lines
ALTER TABLE journal_lines ENABLE ROW LEVEL SECURITY;
ALTER TABLE journal_lines FORCE ROW LEVEL SECURITY;
CREATE POLICY journal_lines_tenant_isolation ON journal_lines
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- fixed_assets
ALTER TABLE fixed_assets ENABLE ROW LEVEL SECURITY;
ALTER TABLE fixed_assets FORCE ROW LEVEL SECURITY;
CREATE POLICY fixed_assets_tenant_isolation ON fixed_assets
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- depreciation_schedules
ALTER TABLE depreciation_schedules ENABLE ROW LEVEL SECURITY;
ALTER TABLE depreciation_schedules FORCE ROW LEVEL SECURITY;
CREATE POLICY depreciation_schedules_tenant_isolation ON depreciation_schedules
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- export_batches
ALTER TABLE export_batches ENABLE ROW LEVEL SECURITY;
ALTER TABLE export_batches FORCE ROW LEVEL SECURITY;
CREATE POLICY export_batches_tenant_isolation ON export_batches
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- export_batch_entries
ALTER TABLE export_batch_entries ENABLE ROW LEVEL SECURITY;
ALTER TABLE export_batch_entries FORCE ROW LEVEL SECURITY;
CREATE POLICY export_batch_entries_tenant_isolation ON export_batch_entries
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- audit_logs
ALTER TABLE audit_logs ENABLE ROW LEVEL SECURITY;
ALTER TABLE audit_logs FORCE ROW LEVEL SECURITY;
CREATE POLICY audit_logs_tenant_isolation ON audit_logs
    USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid);

-- ============================================================================
-- 3. Deferrable Real & Memo Account Balance Constraint Triggers
-- ============================================================================

CREATE OR REPLACE FUNCTION enforce_journal_entry_balance()
RETURNS TRIGGER
LANGUAGE plpgsql
AS $$
DECLARE
    v_tenant_id UUID;
    v_entry_id UUID;
    v_status TEXT;
    v_real_debit NUMERIC(18,4);
    v_real_credit NUMERIC(18,4);
    v_memo_debit NUMERIC(18,4);
    v_memo_credit NUMERIC(18,4);
BEGIN
    IF TG_TABLE_NAME = 'journal_entries' THEN
        v_tenant_id := NEW.tenant_id;
        v_entry_id := NEW.id;
    ELSE
        v_tenant_id := COALESCE(NEW.tenant_id, OLD.tenant_id);
        v_entry_id := COALESCE(NEW.journal_entry_id, OLD.journal_entry_id);
    END IF;

    SELECT approval_status
      INTO v_status
      FROM journal_entries
     WHERE tenant_id = v_tenant_id
       AND id = v_entry_id;

    -- Entry deleted (while draft) or still draft: skip final balance enforcement
    IF NOT FOUND OR v_status NOT IN ('approved', 'exported') THEN
        RETURN NULL;
    END IF;

    -- Verify real accounts (is_memo_account = false): SUM(debit_try) = SUM(credit_try) AND SUM(debit_try) > 0
    SELECT COALESCE(SUM(debit_try), 0), COALESCE(SUM(credit_try), 0)
      INTO v_real_debit, v_real_credit
      FROM journal_lines
     WHERE tenant_id = v_tenant_id
       AND journal_entry_id = v_entry_id
       AND is_memo_account = false;

    IF v_real_debit <> v_real_credit OR v_real_debit <= 0 THEN
        RAISE EXCEPTION
            'Unbalanced or empty real accounts for journal_entry % (debit_try=%, credit_try=%)',
            v_entry_id, v_real_debit, v_real_credit;
    END IF;

    -- Verify memo accounts (is_memo_account = true, e.g. 950/951) separately: SUM(debit_try) = SUM(credit_try)
    SELECT COALESCE(SUM(debit_try), 0), COALESCE(SUM(credit_try), 0)
      INTO v_memo_debit, v_memo_credit
      FROM journal_lines
     WHERE tenant_id = v_tenant_id
       AND journal_entry_id = v_entry_id
       AND is_memo_account = true;

    IF v_memo_debit <> v_memo_credit THEN
        RAISE EXCEPTION
            'Unbalanced memo accounts (950/951) for journal_entry % (debit_try=%, credit_try=%)',
            v_entry_id, v_memo_debit, v_memo_credit;
    END IF;

    RETURN NULL;
END;
$$;

CREATE CONSTRAINT TRIGGER trg_journal_entries_balance
    AFTER INSERT OR UPDATE OF approval_status ON journal_entries
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW
    WHEN (NEW.approval_status IN ('approved', 'exported'))
    EXECUTE FUNCTION enforce_journal_entry_balance();

CREATE CONSTRAINT TRIGGER trg_journal_lines_balance
    AFTER INSERT OR UPDATE OR DELETE ON journal_lines
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW
    EXECUTE FUNCTION enforce_journal_entry_balance();

-- ============================================================================
-- 4. Ledger Immutability & Locked Fiscal Period Guard Triggers
-- ============================================================================

CREATE OR REPLACE FUNCTION guard_journal_lines_immutability()
RETURNS TRIGGER
LANGUAGE plpgsql
AS $$
DECLARE
    v_approval_status TEXT;
    v_period_status TEXT;
BEGIN
    IF TG_OP IN ('UPDATE', 'DELETE') THEN
        SELECT je.approval_status, fp.status
          INTO v_approval_status, v_period_status
          FROM journal_entries je
          JOIN fiscal_periods fp
            ON fp.tenant_id = je.tenant_id
           AND fp.id = je.fiscal_period_id
         WHERE je.tenant_id = OLD.tenant_id
           AND je.id = OLD.journal_entry_id;

        IF v_approval_status IN ('approved', 'exported') THEN
            RAISE EXCEPTION
                'Cannot % journal_lines for journal_entry % with approval_status=%',
                TG_OP, OLD.journal_entry_id, v_approval_status;
        END IF;

        IF v_period_status = 'locked' THEN
            RAISE EXCEPTION
                'Cannot % journal_lines in locked fiscal period for journal_entry %',
                TG_OP, OLD.journal_entry_id;
        END IF;
    END IF;

    IF TG_OP IN ('INSERT', 'UPDATE') THEN
        SELECT je.approval_status, fp.status
          INTO v_approval_status, v_period_status
          FROM journal_entries je
          JOIN fiscal_periods fp
            ON fp.tenant_id = je.tenant_id
           AND fp.id = je.fiscal_period_id
         WHERE je.tenant_id = NEW.tenant_id
           AND je.id = NEW.journal_entry_id;

        IF v_approval_status IN ('approved', 'exported') THEN
            RAISE EXCEPTION
                'Cannot % journal_lines for journal_entry % with approval_status=%',
                TG_OP, NEW.journal_entry_id, v_approval_status;
        END IF;

        IF v_period_status = 'locked' THEN
            RAISE EXCEPTION
                'Cannot % journal_lines in locked fiscal period for journal_entry %',
                TG_OP, NEW.journal_entry_id;
        END IF;
    END IF;

    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER trg_guard_journal_lines_immutability
    BEFORE INSERT OR UPDATE OR DELETE ON journal_lines
    FOR EACH ROW
    EXECUTE FUNCTION guard_journal_lines_immutability();

CREATE OR REPLACE FUNCTION guard_journal_entries_lifecycle()
RETURNS TRIGGER
LANGUAGE plpgsql
AS $$
DECLARE
    v_old_period_status TEXT;
    v_new_period_status TEXT;
BEGIN
    IF TG_OP = 'INSERT' THEN
        SELECT status INTO v_new_period_status
          FROM fiscal_periods
         WHERE tenant_id = NEW.tenant_id
           AND id = NEW.fiscal_period_id;

        IF v_new_period_status = 'locked' THEN
            RAISE EXCEPTION
                'Cannot insert journal_entry into locked fiscal period %',
                NEW.fiscal_period_id;
        END IF;
        RETURN NEW;
    END IF;

    IF TG_OP = 'DELETE' THEN
        SELECT status INTO v_old_period_status
          FROM fiscal_periods
         WHERE tenant_id = OLD.tenant_id
           AND id = OLD.fiscal_period_id;

        IF OLD.approval_status IN ('approved', 'exported') OR v_old_period_status = 'locked' THEN
            RAISE EXCEPTION
                'Cannot delete approved/exported journal_entry % or entry in locked fiscal period',
                OLD.id;
        END IF;
        RETURN OLD;
    END IF;

    -- TG_OP = 'UPDATE'
    SELECT status INTO v_old_period_status
      FROM fiscal_periods
     WHERE tenant_id = OLD.tenant_id
       AND id = OLD.fiscal_period_id;

    SELECT status INTO v_new_period_status
      FROM fiscal_periods
     WHERE tenant_id = NEW.tenant_id
       AND id = NEW.fiscal_period_id;

    -- Block reopening (approved/exported -> draft) when fiscal period is locked
    IF OLD.approval_status IN ('approved', 'exported')
       AND NEW.approval_status = 'draft'
       AND v_old_period_status = 'locked' THEN
        RAISE EXCEPTION
            'Cannot reopen journal_entry % when fiscal period is locked; create a reversing entry instead',
            OLD.id;
    END IF;

    -- Block any mutation in a locked fiscal period
    IF v_old_period_status = 'locked' OR v_new_period_status = 'locked' THEN
        RAISE EXCEPTION
            'Cannot modify journal_entry % in locked fiscal period; use a reversing entry in an open period',
            OLD.id;
    END IF;

    RETURN NEW;
END;
$$;

CREATE TRIGGER trg_guard_journal_entries_lifecycle
    BEFORE INSERT OR UPDATE OR DELETE ON journal_entries
    FOR EACH ROW
    EXECUTE FUNCTION guard_journal_entries_lifecycle();

-- ============================================================================
-- 5. Append-Only Protection for audit_logs
-- ============================================================================

CREATE OR REPLACE FUNCTION guard_audit_logs_append_only()
RETURNS TRIGGER
LANGUAGE plpgsql
AS $$
BEGIN
    RAISE EXCEPTION 'audit_logs is append-only; % is forbidden', TG_OP;
END;
$$;

CREATE TRIGGER trg_guard_audit_logs_append_only
    BEFORE UPDATE OR DELETE ON audit_logs
    FOR EACH ROW
    EXECUTE FUNCTION guard_audit_logs_append_only();
