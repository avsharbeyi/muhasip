# Muhasip Faz 4 — PostgreSQL 16 SQLx RLS, MinIO S3, Argon2id & Üretim Docker Stack Planı

**Goal:** Upgrade Muhasip from local in-memory demo persistence to full production SaaS readiness: PostgreSQL 16 `sqlx` RLS repository (`SELECT set_config('app.current_tenant_id', $1, true)`), local crash-safe JSON persistence fallback (`data/state.json`) for zero-Docker laptops, self-hosted MinIO S3 `ObjectStorage` adapter, Argon2id password hashing, AES-256-GCM AAD vault binding, and production multi-stage Dockerfiles for the complete 5-service `docker-compose.yml`.

**Spec:** [2026-12-02-muhasip-design.md](file:///c:/Users/Atmaca/Desktop/Muhasip/docs/superpowers/specs/2026-12-02-muhasip-design.md) (v1.4 Final)

## Tasks
1. **Task 4-1 (`muhasip-api`):** `db.rs` PostgreSQL 16 `sqlx` RLS pool (`muhasip_app` + `queue_dispatcher` + `begin_tenant_tx` with `set_config`) + atomic local file snapshot persistence (`data/state.json`) so restarting `muhasip-api` without Docker preserves all companies, accounts, vouchers, vault entries, and audit logs.
2. **Task 4-2 (`muhasip-api` + Docker):** `S3MinioStorage` (SigV4 S3-compatible client for self-hosted MinIO), production `Dockerfile` (Rust `muhasip-api`), `web/Dockerfile` (Next.js standalone), and updated `docker-compose.yml`.
3. **Task 4-3 (`muhasip-api`):** Argon2id per-user salted password hashing (`argon2`), AES-256-GCM AAD `(tenant_id, company_id, entry_id)` binding in `vault.rs`, and full TDD test suite verifying persistence, Argon2id, and AAD tamper rejection.
4. **Task 4-4:** Consolidated `pro` review, full workspace tests + `tsc --noEmit`, and fast-forward merge to `main`.
