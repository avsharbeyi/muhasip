# Muhasip Faz 1B — Çok Kiracılı SaaS Platformu (API, DB/RLS, AI Worker & Web UI) Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task.

**Goal:** Build the complete runnable multi-tenant B2B SaaS platform on top of Phase 1A's 6 Rust core crates: subscription/quota billing (`muhasip-billing`), PostgreSQL 16 RLS migrations + self-hosted `docker-compose.yml` (PostgreSQL + MinIO), Axum REST API (`muhasip-api`) with pluggable local/MinIO storage, SMMM review/approval/Luca-export endpoints, internal GPU worker job-lease API + self-hosted `worker-ai` (PaddleOCR + vLLM), and a Next.js Turkish SMMM Office Dashboard (`web/`).

**Architecture:** `muhasip-api` (Axum) wraps the 6 pure-Rust core crates behind JWT/RBAC auth, `muhasip-billing` quota checks, and a pluggable `AppRepository` / `ObjectStorage` layer (supporting both PostgreSQL 16 RLS in production/Docker and an in-memory/local-FS test backend so full API integration tests run with `cargo test --workspace` even when Docker is offline). `worker-ai/` communicates exclusively via internal token-authenticated `/internal/jobs/lease` & `/internal/jobs/{id}/complete` endpoints using `lease_token` fencing.

**Tech Stack:** Rust (`axum 0.8`, `tokio`, `tower-http`, `jsonwebtoken`, `argon2`, `sqlx` or pure SQL migrations + repo trait), PostgreSQL 16 (RLS), MinIO, Python (`worker-ai` for PaddleOCR + vLLM), Next.js / React / TypeScript / Tailwind (`web/`).

**Spec:** [2026-12-02-muhasip-design.md](file:///c:/Users/Atmaca/Desktop/Muhasip/docs/superpowers/specs/2026-12-02-muhasip-design.md) (v1.4 Final)

## Global Constraints

- 100% self-hosted — zero external cloud AI APIs or paid cloud dependencies.
- PostgreSQL RLS MUST use `SELECT set_config('app.current_tenant_id', $1, true)`, `FORCE ROW LEVEL SECURITY`, `NOBYPASSRLS` app role, and composite `(tenant_id, id)` FKs.
- `worker-ai` NEVER receives DB credentials; job leasing uses `(job_id, lease_token)` fencing and short-lived URLs.
- OCR quota overrun uses a `15%` soft grace buffer + warning (no hard-block during KDV week).
- Zero `f32`/`f64` for money/tax calculations; `cargo test --workspace` must stay 100% green with 0 warnings.

---

### Task 1B-1: `muhasip-billing` — Subscription Plans, Quotas & 15% Soft Grace Buffer
- Create `crates/muhasip-billing/` with `PlanTier` (`Ofis30`, `Ofis75`, `Ofis150`, `Kurumsal`), `PlanLimits`, `TenantUsage`, `QuotaDecision` (`Allowed`, `AllowedInGraceBuffer { used, limit, grace_limit }`, `Exceeded { used, hard_limit }`), and `QuotaEnforcer`.
- TDD tests: Layer 1 XML/Excel never consumes OCR quota; OCR within limit -> `Allowed`; OCR between 100% and 115% -> `AllowedInGraceBuffer`; OCR above 115% -> `Exceeded`; company/user count caps enforced.

### Task 1B-2: PostgreSQL 16 Multi-Tenant RLS Migrations & Self-Hosted `docker-compose.yml`
- Create `docker-compose.yml` (PostgreSQL 16 + MinIO + API + GPU Worker profile) and `.env.example`.
- Create `migrations/0001_initial_schema.sql` and `migrations/0002_rls_and_triggers.sql` implementing every v1.4 spec table (`tenants`, `users`, `memberships`, `companies`, `company_accounts`, `fiscal_periods`, `document_files`, `documents`, `document_file_links`, `extraction_jobs`, `company_classification_memory`, `journal_entries`, `journal_lines`, `fixed_assets`, `export_batches`, `export_batch_entries`, `audit_logs`), composite `(tenant_id, id)` FKs, `FORCE ROW LEVEL SECURITY` fail-closed policies, `queue_dispatcher` role, and `DEFERRABLE` real/memo balance + immutability triggers.

### Task 1B-3: `muhasip-api` Core Server — Auth/RBAC, Storage Abstraction, Tenant/Company/Account Routes
- Create `crates/muhasip-api/` (library + binary `muhasip-api` on Axum 0.8 + Tokio).
- `ObjectStorage` trait (`LocalFsStorage` + MinIO/S3 config stub), JWT + Argon2 auth, RBAC middleware (`office_owner`, `accountant`, `intern`, `client_readonly`), `AppState` with in-memory tenant-isolated store (for instant zero-Docker `cargo test` & local demo) plus PostgreSQL RLS SQLx adapter module.
- Routes: `/health`, `/api/v1/auth/login`, `/api/v1/billing/status`, `/api/v1/companies` (create/list + Vergi Levhası text/file onboarding), `/api/v1/companies/{id}/accounts/import-luca` (CP1254 CSV import & list).

### Task 1B-4: `muhasip-api` Ingestion, Review Queue, Approval/Reopen & Luca Export Routes
- Routes:
  - `POST /api/v1/companies/{id}/documents/upload` (accepts UBL-TR XML or ZIP archive; runs `unpack_zip_safely` + SHA-256 dedup + `parse_ubl_tr_invoice` + `RuleEngine::classify` → auto-creates Draft `JournalEntry` or enqueues `classify_items` / Review Queue).
  - `GET /api/v1/companies/{id}/vouchers` & `POST /api/v1/companies/{id}/vouchers/{vid}/approve` & `POST /api/v1/companies/{id}/vouchers/{vid}/reopen` (increments `entry_version` + writes non-PII `audit_logs`).
  - `POST /api/v1/companies/{id}/memory` (SMMM saves correction to `MemoryStore` with mega-vendor guard).
  - `POST /api/v1/companies/{id}/exports/luca` (runs `PreFlightValidator` + `LucaExportAdapter` delta-only `.xlsx` / `.csv` download).
- Full Axum HTTP integration tests (`tower::ServiceExt::oneshot`) proving end-to-end API flow!

### Task 1B-5: Internal Job-Lease API & Self-Hosted `worker-ai/` (PaddleOCR + vLLM)
- Add `/internal/jobs/lease` & `/internal/jobs/{id}/complete` (service-token protected, `lease_token` fencing, `lease_expires_at` expiry).
- Create `worker-ai/` (`pyproject.toml`, `worker_ai/main.py`, `worker_ai/ocr.py`, `worker_ai/vlm.py`, `worker_ai/schemas.py`, `Dockerfile`) implementing Tier 3A (PaddleOCR + local 7B OpenAI-compatible vLLM) and Tier 3B (Qwen2.5-VL fallback) with strict Pydantic JSON schema validation.

### Task 1B-6: `web/` Next.js SMMM Office Dashboard
- Scaffold clean Next.js + TypeScript + Tailwind UI in `web/` matching Muhasip's executive Navy/Teal visual identity:
  - Login & Ofis Özeti (kota çubuğu, mükellef sayısı, bekleyen onaylar)
  - Mükellefler (Vergi Levhası ile yeni mükellef ekleme + Luca Hesap Planı CSV yükleme)
  - Toplu Evrak Yükleme (ZIP/XML/PDF sürükle-bırak)
  - SMMM Onay Kuyruğu (fiş satırlarını inceleme, onaylama, taslağa geri alma, firmaya öğretme)
  - Luca `.xlsx` / `.csv` Tek Tıkla İndirme
- Verify `npm run build` succeeds cleanly with 0 TypeScript errors.
