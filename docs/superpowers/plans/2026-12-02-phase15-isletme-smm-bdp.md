# Muhasip Faz 1.5 — İşletme Defteri, Serbest Meslek & GİB BDP KDV-1/KDV-2 XML Planı

**Goal:** Add single-entry accounting (`İşletme Defteri` & `Serbest Meslek` with cash-basis recognition) and direct **GİB BDP KDV-1 / KDV-2 XML** + **Luca İşletme** export across `muhasip-ledger`, `muhasip-export`, `muhasip-api`, and `web/`.

**Spec:** [2026-12-02-muhasip-design.md](file:///c:/Users/Atmaca/Desktop/Muhasip/docs/superpowers/specs/2026-12-02-muhasip-design.md) (v1.4 Final)

## Tasks
1. **Task 1.5-1 (`muhasip-ledger`):** Single-entry book engine (`SingleEntryRecord`, `DefterBeyanCategory`, `build_single_entry_records`, cash-basis `payment_date` guard for `SerbestMeslek`, binek araç %70/%30 split, `summarize_single_entry_period`).
2. **Task 1.5-2 (`muhasip-export`):** GİB BDP `KDV-1` & `KDV-2` XML builders (`GibBdpKdv1Exporter`, `GibBdpKdv2Exporter`) enforcing 7491 Sayılı Kanun (excluding unpaid `191.90` from KDV-1 deductible VAT) + `LucaIsletmeExportAdapter`.
3. **Task 1.5-3 (`muhasip-api`):** Single-entry routes + `/api/v1/companies/{id}/exports/gib-bdp` & `/exports/luca-isletme` with RBAC + tenant isolation + integration tests.
4. **Task 1.5-4 (`web/`):** GİB BDP KDV-1 / KDV-2 XML download buttons + İşletme / Serbest Meslek single-entry ledger view.
