# Muhasip Faz 3 — KDV İade Listeleri, SGK Teşvik, Mali Risk/Adat & Vergi Simülatörü Planı

**Goal:** Deliver Phase 3 high-value SMMM office modules: GİB-format İndirilecek & Yüklenilen KDV Excel lists, SGK incentive savings analyzer (5510/6111), Cash (100) / Partner (131) Adat & financial risk engine, "What-If" Tax Simulators (Passenger Car Purchase & Şahıs vs. Ltd. comparison), REST API endpoints, and executive Web UI tab.

**Spec:** [2026-12-02-muhasip-design.md](file:///c:/Users/Atmaca/Desktop/Muhasip/docs/superpowers/specs/2026-12-02-muhasip-design.md) (v1.4 Final)

## Tasks
1. **Task 3-1 (`muhasip-export` + `muhasip-rules`):** `kdv_iade.rs` (GİB İndirilecek & Yüklenilen KDV `.xlsx`) + `phase3_analytics.rs` (SGK incentives, 100/131 Adat & risk analyzer, Binek Araç & Şahıs vs. Ltd. What-If Tax Simulators).
2. **Task 3-2 (`muhasip-api`):** Phase 3 REST endpoints (`/exports/kdv-iade`, `/analytics/sgk-incentives`, `/analytics/risk-adat`, `/analytics/tax-simulator`) + HTTP integration tests.
3. **Task 3-3 (`web/`):** Phase 3 `Phase3Panel.tsx` UI tab wired to `DashboardView.tsx` & `web/src/lib/api.ts`.
4. **Task 3-4:** Consolidated `pro` review, full workspace tests + `tsc --noEmit`, and fast-forward merge to `main`.
