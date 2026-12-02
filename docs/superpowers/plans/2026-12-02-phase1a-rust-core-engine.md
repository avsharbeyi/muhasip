# Muhasip Faz 1A — Rust Çekirdek Muhasebe Motoru Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build and test the 100% pure-Rust core accounting engine of Muhasip (domain types, date-versioned Turkish tax parameters, safe ZIP/CP1254/UBL-TR/Luca-CSV/Vergi-Levhası parsers, NACE + company memory + Turkish tax rule engine, TDHP double-entry ledger with binek araç kıst amortisman, and Pre-Flight + Luca Excel/CSV exporter) as an independently verifiable Cargo workspace before wiring PostgreSQL/Axum/Web UI in Plan 1B.

**Architecture:** Modular Rust Cargo workspace (`crates/muhasip-*`) with strict acyclic dependency flow: `domain` → `tax-params` → `parsers` → `rules` → `ledger` → `export`. Every monetary value uses `rust_decimal::Decimal` (TRY statutory ledger with optional FX memo), every tax rule resolves by `effective_from <= document_date`, and every exported voucher passes separate real/memo balance and e-Defter 1:1 pre-flight checks.

**Tech Stack:** Rust (Edition 2021, MSRV 1.80+), `rust_decimal`, `chrono`, `serde`, `toml`, `thiserror`, `encoding_rs`, `zip`, `quick-xml`, `calamine`, `rust_xlsxwriter`, `uuid`. *(Prerequisite on host machine: Rust toolchain `rustup`/`cargo` installed before running `cargo test`.)*

**Spec:** [2026-12-02-muhasip-design.md](file:///c:/Users/Atmaca/Desktop/Muhasip/docs/superpowers/specs/2026-12-02-muhasip-design.md) (v1.4 Final)

## Global Constraints

- Zero floating-point (`f32`/`f64`) arithmetic for money, tax rates, or quantities — use `rust_decimal::Decimal` everywhere (`NUMERIC(18,4)` equivalent).
- Zero hardcoded Turkish tax caps/rates inside Rust code — all caps/rates load from `tax-data/effective_YYYY_MM_DD.toml` resolved by `effective_from <= document_date`.
- Statutory ledger lines balance strictly in TRY (`debit_try`, `credit_try`) with separate balance checks for real (`is_memo_account = false`, sum > 0) and memo (`950`/`951`, `is_memo_account = true`) lines.
- All text/CSV inputs must auto-detect UTF-8 and Turkish `Windows-1254` (CP1254) via `encoding_rs`.
- ZIP extraction must enforce max file count, max uncompressed bytes, max compression ratio, and reject path traversal (`..` / absolute paths).
- No third-party cloud AI SDKs or external network calls in any core crate.

## Review Focus

1. **CP1254 Turkish characters (`İ, ı, ğ, ş, ç, ö, ü`) in Luca CSV files** — must decode cleanly without panicking or producing replacement characters (`\u{FFFD}`) (pinned in Task 3).
2. **Multi-VAT + 70/30 passenger car split `0.01 TL` rounding drift** — e.g., `100.01 TL` base + `%20` VAT split 70/30 must still satisfy `SUM(debit_try) == SUM(credit_try)` exactly to the kuruş (pinned in Task 6).
3. **Mid-year Turkish tax parameter switch** — a document dated `2023-07-09` vs `2023-07-10` (or two `effective_from` dates in the same year) must resolve distinct parameter snapshots (pinned in Task 2).
4. **Şahıs şirketi receiving invoices addressed to either VKN or TCKN, plus ÖKC receipt with no buyer VKN** — neither may falsely trigger `wrong_company_vkn` (pinned in Task 4).
5. **Mega-vendor (`Shell`, `Migros`, `Trendyol`) memory guard & rent-a-car passenger-car cap exemption** — `vkn_only` memory rule must be rejected for mega-vendors, and `is_passenger_car_cap_exempt = true` must book 100% deductible with zero KKEG/950/951 (pinned in Task 5).

---

## File Structure Map

```text
muhasip/
├── Cargo.toml
├── tax-data/
│   ├── effective_2025_01_01.toml
│   ├── effective_2026_01_01.toml
│   └── nace_rules.toml
└── crates/
    ├── muhasip-domain/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── tax_id.rs          # VKN (10-digit) & TCKN (11-digit) checksum validators
    │       ├── company.rs         # CompanyProfile, BookType, EntityType, FleetType
    │       ├── document.rs        # NormalizedDocument, NormalizedLine, Direction, PaymentMethod
    │       └── account.rs         # AccountCode, CompanyAccount, AccountSource
    ├── muhasip-tax-params/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       └── registry.rs        # TaxParamRegistry::load_dir & resolve_for_date
    ├── muhasip-parsers/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── encoding.rs        # UTF-8 / Windows-1254 auto-decoder
    │       ├── archive.rs         # Safe ZIP unpacker (zip-bomb & path-traversal guard)
    │       ├── luca_accounts.rs   # Semicolon-delimited Luca Chart of Accounts CSV parser
    │       ├── ubl_tr.rs          # UBL-TR e-Fatura/e-Arşiv XML parser + ownership/direction check
    │       └── vergi_levhasi.rs   # Deterministic Vergi Levhası text extractor
    ├── muhasip-rules/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── memory.rs          # CompanyClassificationMemory + mega-vendor guard
    │       ├── nace.rs            # NACE sector rule lookup
    │       └── engine.rs          # RuleEngine::classify -> Resolved | NeedsAiClassification
    ├── muhasip-ledger/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── rounding.rs        # Deterministic kuruş (0.01 TRY) distribution
    │       ├── voucher.rs         # JournalEntry, JournalLine, build_voucher, balance verification
    │       └── depreciation.rs    # FixedAsset & binek araç kıst amortisman calculator
    └── muhasip-export/
        ├── Cargo.toml
        └── src/
            ├── lib.rs
            ├── preflight.rs       # Phase 1 intra-entry PreFlightValidator
            └── luca.rs            # ExportAdapter trait + LucaExportAdapter (.xlsx/.csv + delta)
```

---

### Task 1: Cargo Workspace & `muhasip-domain`

**Files:**
- Create: `Cargo.toml`
- Create: `crates/muhasip-domain/Cargo.toml`
- Create: `crates/muhasip-domain/src/lib.rs`
- Create: `crates/muhasip-domain/src/tax_id.rs`
- Create: `crates/muhasip-domain/src/company.rs`
- Create: `crates/muhasip-domain/src/document.rs`
- Create: `crates/muhasip-domain/src/account.rs`
- Test: `crates/muhasip-domain/tests/domain_tests.rs`

**Interfaces:**
- Consumes: none (root crate)
- Produces:
  - `Vkn::parse(&str) -> Result<Vkn, DomainError>`, `Tckn::parse(&str) -> Result<Tckn, DomainError>`
  - `CompanyProfile { vkn: Option<Vkn>, tckn: Option<Tckn>, sgk_workplace_nos: Vec<String>, primary_nace: String, book_type: BookType, entity_type: EntityType, is_edefter_subject: bool, fleet_type: FleetType, is_passenger_car_cap_exempt: bool, kkeg_policy: KkegExpensePolicy }`
  - `NormalizedDocument`, `NormalizedLine`, `DocumentType`, `DocumentDirection`, `InvoiceLifecycleStatus`, `PaymentMethod`
  - `CompanyAccount { root_code: String, account_code: String, name: String, counterparty_vkn: Option<String>, source: AccountSource }`

- [ ] **Step 1: Initialize git repo (if not initialized) and create workspace `Cargo.toml` + `crates/muhasip-domain/Cargo.toml`**

Workspace `Cargo.toml` lists all 6 crates under `[workspace] members = ["crates/*"]` and pins shared dependencies (`rust_decimal = { version = "1.36", features = ["serde-with-str"] }`, `chrono = { version = "0.4", features = ["serde"] }`, `serde = { version = "1", features = ["derive"] }`, `thiserror = "2"`, `uuid = { version = "1", features = ["v4", "serde"] }`).

- [ ] **Step 2: Write failing tests in `crates/muhasip-domain/tests/domain_tests.rs`**

```rust
use muhasip_domain::tax_id::{Tckn, Vkn};

#[test]
fn validates_turkish_vkn_checksum() {
    assert!(Vkn::parse("1234567890").is_ok()); // valid mod-10 VKN
    assert!(Vkn::parse("1234567891").is_err());
    assert!(Vkn::parse("12345").is_err());
}

#[test]
fn validates_turkish_tckn_checksum() {
    assert!(Tckn::parse("10000000146").is_ok()); // valid Turkish TCKN checksum
    assert!(Tckn::parse("01234567890").is_err()); // leading zero invalid
    assert!(Tckn::parse("10000000147").is_err());
}
```

- [ ] **Step 3: Run test to verify it fails**

Run: `cargo test -p muhasip-domain`
Expected: FAIL (missing modules/types).

- [ ] **Step 4: Implement `tax_id.rs`, `company.rs`, `document.rs`, `account.rs`, and `lib.rs`**

Implement standard Turkish VKN 10-digit checksum and TCKN 11-digit checksum (`d10 = ((odd_sum*7 - even_sum) mod 10)`, `d11 = sum(d1..d10) mod 10`, `d1 != 0`). Define all core enums and structs using `Decimal` and `NaiveDate`.

- [ ] **Step 5: Run tests to verify pass**

Run: `cargo test -p muhasip-domain`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml crates/muhasip-domain
git commit -m "feat(domain): add cargo workspace and core Turkish accounting domain types"
```

---

### Task 2: `muhasip-tax-params` & Date-Versioned `tax-data/`

**Files:**
- Create: `tax-data/effective_2025_01_01.toml`
- Create: `tax-data/effective_2026_01_01.toml`
- Create: `crates/muhasip-tax-params/Cargo.toml`
- Create: `crates/muhasip-tax-params/src/lib.rs`
- Create: `crates/muhasip-tax-params/src/registry.rs`
- Test: `crates/muhasip-tax-params/tests/params_tests.rs`

**Interfaces:**
- Consumes: `rust_decimal::Decimal`, `chrono::NaiveDate`
- Produces:
  - `TaxParameters { effective_from: NaiveDate, vat_rates: Vec<Decimal>, passenger_car_deductible_ratio: Decimal, passenger_car_kkeg_ratio: Decimal, passenger_car_monthly_rent_cap_try: Decimal, passenger_car_otv_kdv_expense_cap_try: Decimal, passenger_car_depr_cap_excl_tax_try: Decimal, passenger_car_depr_cap_incl_tax_try: Decimal, fixed_asset_direct_expense_limit_try: Decimal, rent_withholding_rate: Decimal, smm_withholding_rate: Decimal }`
  - `TaxParamRegistry::load_from_dir(path: &Path) -> Result<Self, TaxParamError>`
  - `TaxParamRegistry::resolve_for_date(&self, doc_date: NaiveDate) -> Result<&TaxParameters, TaxParamError>`

- [ ] **Step 1: Write failing tests in `crates/muhasip-tax-params/tests/params_tests.rs`**

Include test for `resolve_for_date` across year boundaries AND mid-year change (e.g., two snapshots `2025-01-01` and `2025-07-01` in a temp dir: `2025-06-30` resolves the Jan snapshot, `2025-07-01` resolves the Jul snapshot; date before earliest snapshot returns `Err(TaxParamError::NoSnapshotForDate)`).

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p muhasip-tax-params`
Expected: FAIL.

- [ ] **Step 3: Create `tax-data/effective_2025_01_01.toml`, `tax-data/effective_2026_01_01.toml`, and implement `registry.rs`**

Sort snapshots descending by `effective_from`; `resolve_for_date` picks the first snapshot where `effective_from <= doc_date`.

- [ ] **Step 4: Run test to verify pass**

Run: `cargo test -p muhasip-tax-params`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add tax-data crates/muhasip-tax-params
git commit -m "feat(tax-params): add effective_from date-versioned Turkish tax parameter registry"
```

---

### Task 3: `muhasip-parsers` — Encoding (CP1254/UTF-8), Safe ZIP & Luca CSV Account Plan

**Files:**
- Create: `crates/muhasip-parsers/Cargo.toml`
- Create: `crates/muhasip-parsers/src/lib.rs`
- Create: `crates/muhasip-parsers/src/encoding.rs`
- Create: `crates/muhasip-parsers/src/archive.rs`
- Create: `crates/muhasip-parsers/src/luca_accounts.rs`
- Test: `crates/muhasip-parsers/tests/luca_and_archive_tests.rs`

**Interfaces:**
- Consumes: `muhasip_domain::account::{CompanyAccount, AccountSource}`
- Produces:
  - `decode_turkish_text(bytes: &[u8]) -> String` (UTF-8 first; falls back to `encoding_rs::WINDOWS_1254`)
  - `unpack_zip_safely(bytes: &[u8], limits: ZipLimits) -> Result<Vec<ExtractedArchiveFile>, ParserError>`
  - `parse_luca_account_plan_csv(bytes: &[u8]) -> Result<Vec<CompanyAccount>, ParserError>` (parses `;`-delimited `KOD;AD;`, derives `root_code` from first 3 digits)

- [ ] **Step 1: Write failing tests in `crates/muhasip-parsers/tests/luca_and_archive_tests.rs`**

Tests must verify:
1. CP1254-encoded Luca CSV bytes (`"100;KASA;\r\n102.01.01;AAAAA Bankası Üsküdar Şb.TL;\r\n"`) decode Turkish chars (`ı, Ü, Ş`) accurately with zero `\u{FFFD}` and set `root_code = "102"`.
2. Safe ZIP rejects path traversal (`../evil.xml`) with `ParserError::UnsafeArchivePath`.
3. Safe ZIP rejects exceeding `max_total_bytes` or `max_files` with `ParserError::ArchiveLimitExceeded`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p muhasip-parsers`
Expected: FAIL.

- [ ] **Step 3: Implement `encoding.rs`, `archive.rs`, and `luca_accounts.rs`**

Use `encoding_rs::WINDOWS_1254` and `zip::ZipArchive` reading bounded chunks per entry rather than trusting ZIP header uncompressed size alone.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test -p muhasip-parsers`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/muhasip-parsers
git commit -m "feat(parsers): add CP1254 decoder, safe ZIP unpacker, and Luca CSV account plan parser"
```

---

### Task 4: `muhasip-parsers` — UBL-TR XML Parser & Vergi Levhası Text Extractor

**Files:**
- Create: `crates/muhasip-parsers/src/ubl_tr.rs`
- Create: `crates/muhasip-parsers/src/vergi_levhasi.rs`
- Modify: `crates/muhasip-parsers/src/lib.rs`
- Test: `crates/muhasip-parsers/tests/ubl_and_tax_cert_tests.rs`

**Interfaces:**
- Consumes: `muhasip_domain::{CompanyProfile, NormalizedDocument, NormalizedLine, DocumentDirection, Vkn, Tckn}`
- Produces:
  - `parse_ubl_tr_invoice(xml_bytes: &[u8], company: &CompanyProfile) -> Result<NormalizedDocument, ParserError>`
  - `parse_vergi_levhasi_text(text: &str) -> Result<TaxCertificateData, ParserError>`

- [ ] **Step 1: Write failing tests in `crates/muhasip-parsers/tests/ubl_and_tax_cert_tests.rs`**

Tests must cover:
1. UBL-TR purchase invoice with multiple VAT rates (`%10` and `%20`) and `TEVKIFAT` (`5/10`) parses `ettn`, `document_date`, `direction = Purchase`, lines, and tevkifat ratio accurately.
2. UBL-TR sales return (`InvoiceTypeCode = IADE` where supplier == company) sets `direction = SaleReturn`.
3. Şahıs şirketi with both `vkn` and `tckn` accepts a UBL-TR invoice addressed to its `tckn` without `WrongCompanyVkn`; an invoice where neither party matches returns `Err(ParserError::WrongCompanyVkn)`.
4. Vergi Levhası text sample extracts VKN, title, tax office, and 6-digit NACE code (`62.01.01`).

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p muhasip-parsers --test ubl_and_tax_cert_tests`
Expected: FAIL.

- [ ] **Step 3: Implement `ubl_tr.rs` (using `quick-xml`) and `vergi_levhasi.rs`**

Strip XML namespace prefixes (`cbc:`, `cac:`) cleanly during event parsing; match both `company.vkn` and `company.tckn` before raising `WrongCompanyVkn`.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test -p muhasip-parsers`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/muhasip-parsers
git commit -m "feat(parsers): add UBL-TR XML invoice parser and Vergi Levhasi text extractor"
```

---

### Task 5: `muhasip-rules` — NACE Matrix, Company Memory & Turkish Tax Rules

**Files:**
- Create: `tax-data/nace_rules.toml`
- Create: `crates/muhasip-rules/Cargo.toml`
- Create: `crates/muhasip-rules/src/lib.rs`
- Create: `crates/muhasip-rules/src/memory.rs`
- Create: `crates/muhasip-rules/src/nace.rs`
- Create: `crates/muhasip-rules/src/engine.rs`
- Test: `crates/muhasip-rules/tests/rules_tests.rs`

**Interfaces:**
- Consumes: `muhasip_domain::*`, `muhasip_tax_params::TaxParameters`
- Produces:
  - `ClassificationMemoryRule { direction: DocumentDirection, counterparty_vkn: String, match_scope: MemoryMatchScope, item_pattern: Option<String>, target_account: String, expense_policy: ExpensePolicy }`
  - `MemoryStore::register_rule(&mut self, rule: ClassificationMemoryRule) -> Result<(), RuleError>` (rejects `VknOnly` for mega-vendor VKN list)
  - `RuleEngine::classify(doc: &NormalizedDocument, company: &CompanyProfile, params: &TaxParameters, memory: &MemoryStore) -> RuleOutcome`
  - `RuleOutcome::Resolved(Vec<ClassifiedLine>) | RuleOutcome::NeedsAiClassification(AiClassificationPrompt)`

- [ ] **Step 1: Write failing tests in `crates/muhasip-rules/tests/rules_tests.rs`**

Tests must verify:
1. **Software NACE (`62.01`) + `FleetType::PassengerOnly` fuel purchase** → `770` %70 deductible + %30 KKEG (both base and VAT) + `emit_memo_950_951 = true`.
2. **Rent-a-car / Taxi (`is_passenger_car_cap_exempt = true`) fuel purchase** → %100 deductible, zero KKEG, `emit_memo_950_951 = false`.
3. **7491 Tevkifat purchase** → vendor VAT goes to regular `191`, withheld KDV-2 portion flagged `vat2_pending_payment_account = true` (separate `191.xx` sub-account).
4. **Mega-vendor guard** → registering `MemoryMatchScope::VknOnly` for a flagged mega-vendor (e.g., Shell/Migros/Trendyol VKN) returns `Err(RuleError::MegaVendorRequiresItemPattern)`.
5. **Unrecognized item** with no memory/NACE match returns `RuleOutcome::NeedsAiClassification`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p muhasip-rules`
Expected: FAIL.

- [ ] **Step 3: Create `tax-data/nace_rules.toml` and implement `memory.rs`, `nace.rs`, `engine.rs`**

Follow the exact priority order from Spec §7.2: Mandatory tax rules → Company memory (keyed by `direction` + `vkn` + optional `item_pattern`) → NACE + CompanyProfile → `NeedsAiClassification`.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test -p muhasip-rules`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add tax-data/nace_rules.toml crates/muhasip-rules
git commit -m "feat(rules): add NACE matrix, mega-vendor guarded memory, and Turkish tax rule engine"
```

---

### Task 6: `muhasip-ledger` — TDHP Voucher Builder, Kuruş Rounding & Kıst Amortisman

**Files:**
- Create: `crates/muhasip-ledger/Cargo.toml`
- Create: `crates/muhasip-ledger/src/lib.rs`
- Create: `crates/muhasip-ledger/src/rounding.rs`
- Create: `crates/muhasip-ledger/src/voucher.rs`
- Create: `crates/muhasip-ledger/src/depreciation.rs`
- Test: `crates/muhasip-ledger/tests/ledger_tests.rs`

**Interfaces:**
- Consumes: `muhasip_domain::*`, `muhasip_rules::ClassifiedLine`, `muhasip_tax_params::TaxParameters`
- Produces:
  - `split_ratio_try(total: Decimal, ratio_a: Decimal) -> (Decimal, Decimal)` (exact to 2 decimals, sum always equals `total`)
  - `JournalEntry`, `JournalLine { account_code: String, debit_try: Decimal, credit_try: Decimal, orig_currency: Option<String>, orig_amount: Option<Decimal>, fx_rate: Option<Decimal>, is_memo_account: bool }`
  - `build_tdhp_voucher(doc: &NormalizedDocument, lines: &[ClassifiedLine], company: &CompanyProfile, posting_date: NaiveDate) -> Result<JournalEntry, LedgerError>`
  - `verify_voucher_balance(entry: &JournalEntry) -> Result<(), LedgerError>` (asserts real lines balanced > 0 AND memo lines balanced separately)
  - `calculate_depreciation_schedule(asset: &FixedAssetInput, params: &TaxParameters) -> Result<Vec<AnnualDepreciationRow>, LedgerError>`

- [ ] **Step 1: Write failing tests in `crates/muhasip-ledger/tests/ledger_tests.rs`**

Tests must verify:
1. **Kuruş rounding:** `100.01 TRY` base + `%20` VAT (`20.00 TRY`) split 70/30 produces a voucher where `verify_voucher_balance` passes with exact `0.00` diff on both real lines and `950`/`951` memo lines.
2. **Late invoice (`document_date = 2026-03-29`, `posting_date = 2026-04-05`):** preserves both dates independently.
3. **Binek araç kıst amortisman:** Passenger car acquired `2026-10-15`, 5-year useful life → Year 1 counts 3 full months (Oct, Nov, Dec = 3/12 of annual), Years 2–4 = 12/12 each, Year 5 = 12/12 + remaining 9/12; cap excess split into KKEG. Second-hand car attempting `OtvKdvElection::ExpenseUpToCap` returns `Err(LedgerError::SecondHandCannotExpenseOtvKdv)`.
4. **Unbalanced memo line cannot mask unbalanced real line:** `verify_voucher_balance` rejects an entry where `real_debit - real_credit = +10` and `memo_debit - memo_credit = -10`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p muhasip-ledger`
Expected: FAIL.

- [ ] **Step 3: Implement `rounding.rs`, `voucher.rs`, and `depreciation.rs`**

Round to 2 decimal places (`MidpointAwayFromZero`), assign `b = total - a` so `a + b == total` identically. Emit paired `950` (Dr) / `951` (Cr) with `is_memo_account = true`.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test -p muhasip-ledger`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/muhasip-ledger
git commit -m "feat(ledger): add TRY TDHP voucher engine, kurus rounding, and kist amortisman calculator"
```

---

### Task 7: `muhasip-export` — Pre-Flight Validator & Luca Delta-Only Exporter

**Files:**
- Create: `crates/muhasip-export/Cargo.toml`
- Create: `crates/muhasip-export/src/lib.rs`
- Create: `crates/muhasip-export/src/preflight.rs`
- Create: `crates/muhasip-export/src/luca.rs`
- Test: `crates/muhasip-export/tests/export_tests.rs`

**Interfaces:**
- Consumes: `muhasip_domain::CompanyAccount`, `muhasip_ledger::JournalEntry`
- Produces:
  - `PreFlightValidator::validate_phase1(entries: &[JournalEntry], accounts: &[CompanyAccount], is_edefter: bool) -> PreFlightReport`
  - `ExportAdapter` trait: `export(&self, entries: &[JournalEntry], prev_exported: &[ExportedEntryRef]) -> Result<ExportOutput, ExportError>`
  - `LucaExportAdapter::export_xlsx(...) -> Result<Vec<u8>, ExportError>` & `export_csv_cp1254(...) -> Result<Vec<u8>, ExportError>`

- [ ] **Step 1: Write failing tests in `crates/muhasip-export/tests/export_tests.rs`**

Tests must verify:
1. `PreFlightValidator` rejects any voucher referencing an account code missing from `company_accounts`, or violating `1 Source = 1 Entry` when `is_edefter = true`.
2. **Delta-only re-export:** Given 3 entries where Entry 1 was already exported at `version = 1`, Entry 2 was exported at `version = 1` and is now `version = 2`, and Entry 3 is new → `LucaExportAdapter` exports ONLY Entry 2 (with a `ModifiedAlreadyExported` warning) and Entry 3, skipping Entry 1.
3. Generated `.xlsx` bytes parse cleanly with `calamine` and preserve exact TRY debit/credit totals.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p muhasip-export`
Expected: FAIL.

- [ ] **Step 3: Implement `preflight.rs` and `luca.rs` (using `rust_xlsxwriter` + `encoding_rs`)**

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test -p muhasip-export`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/muhasip-export
git commit -m "feat(export): add Phase 1 Pre-Flight validator and Luca delta-only XLSX/CSV exporter"
```

---

### Task 8: End-to-End Phase 1A Pipeline Integration Test

**Files:**
- Create: `crates/muhasip-export/tests/e2e_phase1a_pipeline.rs`

**Interfaces:**
- Consumes: all 6 crates (`domain`, `tax-params`, `parsers`, `rules`, `ledger`, `export`)
- Produces: full end-to-end verification test proving the complete Turkish accounting pipeline works from raw inputs to Luca `.xlsx` output.

- [ ] **Step 1: Write end-to-end test in `crates/muhasip-export/tests/e2e_phase1a_pipeline.rs`**

Pipeline exercised in one test:
1. Parse sample Vergi Levhası text → build `CompanyProfile` (`62.01` Software, `FleetType::PassengerOnly`, `is_edefter_subject = true`).
2. Load `tax-data/effective_2026_01_01.toml` via `TaxParamRegistry`.
3. Parse CP1254 Luca Chart of Accounts CSV.
4. Unpack a test ZIP containing a UBL-TR fuel purchase XML (multi-rate VAT) and a UBL-TR tevkifatlı service invoice XML.
5. Classify both through `RuleEngine` → build balanced TRY TDHP vouchers via `muhasip-ledger` → pass `PreFlightValidator` → export Luca `.xlsx` → read back with `calamine` and assert exact row count, `770`/`191`/`191.xx`/`689`/`950`/`951`/`320` codes, and `SUM(debit) == SUM(credit)`.

- [ ] **Step 2: Run full workspace test suite**

Run: `cargo test --workspace`
Expected: ALL unit + integration tests across all 6 crates PASS with 0 warnings.

- [ ] **Step 3: Commit**

```bash
git add crates/muhasip-export/tests/e2e_phase1a_pipeline.rs
git commit -m "test(e2e): verify complete Phase 1A Rust accounting pipeline to Luca XLSX"
```
