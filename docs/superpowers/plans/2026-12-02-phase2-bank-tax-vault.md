# Muhasip Faz 2 — Banka Ekstreleri, Kümülatif Mizan, FGK/Asgari KV & Şifreli Kasa Planı

**Goal:** Add bank statement ingestion (`.xls`/`.xlsx`/`.csv`/MT940) with e-Defter daily bank vouchers & cumulative Trial Balance (Mizan), advanced Turkish corporate tax calculators (FGK %10 KKEG, Yurt İçi Asgari KV %10, Export/Manufacturing discounts, TCMB FX valuation), AES-256-GCM Encrypted Client Vault + Mali Mühür expiry alerts + E-Tebligat deadline tracking, and full Web UI tabs.

**Spec:** [2026-12-02-muhasip-design.md](file:///c:/Users/Atmaca/Desktop/Muhasip/docs/superpowers/specs/2026-12-02-muhasip-design.md) (v1.4 Final)

## Tasks
1. **Task 2-1 (`muhasip-parsers` + `muhasip-ledger`):** Bank statement parser (`.xls`/`.xlsx` via `calamine`, CP1254 `.csv`, MT940) + e-Defter daily bank-account summary voucher builder (`102 ↔ 120/320/108/780/360/361`) + cumulative `TrialBalance` (Mizan) & negative Cash/Bank (`100`/`102`) validator.
2. **Task 2-2 (`muhasip-rules` + `muhasip-ledger`):** FGK (%10 KKEG), Yurt İçi Asgari Kurumlar Vergisi (%10), İhracat (5 puan) / Üretim (1 puan) KV discount, and TCMB FX period-end valuation (`646`/`656`).
3. **Task 2-3 (`muhasip-api`):** AES-256-GCM Encrypted Vault (`aes-gcm`) + Mali Mühür alerts, E-Tebligat statutory deadline tracker, Bank import, Trial Balance, and Corporate Tax API routes + integration tests.
4. **Task 2-4 (`web/`):** Banka & Mizan, Vergi Hesapları (FGK/Asgari KV), and Şifreli Kasa & E-Tebligat tabs in `web/`.
5. **Task 2-5:** Full workspace test & TypeScript verification + fast-forward merge to `main`.
