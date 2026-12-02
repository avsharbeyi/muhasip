use muhasip_domain::CompanyProfile;
use muhasip_ledger::{JournalEntry, SingleEntryKind, SingleEntryRecord};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::ExportError;

/// Taxpayer metadata and period context for GİB BDP (Beyanname Düzenleme Programı) XML output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BdpTaxpayerInfo {
    pub vkn_or_tckn: String,
    pub title: String,
    pub tax_office: String,
    pub year: i32,
    pub month: u8,
    pub previous_carried_vat_try: Decimal,
}

impl BdpTaxpayerInfo {
    /// Builds `BdpTaxpayerInfo` from a `CompanyProfile`, preferring VKN over TCKN.
    pub fn from_company(
        company: &CompanyProfile,
        title: impl Into<String>,
        tax_office: impl Into<String>,
        year: i32,
        month: u8,
        previous_carried_vat_try: Decimal,
    ) -> Self {
        let vkn_or_tckn = company
            .vkn
            .as_ref()
            .map(|v| v.as_str().to_string())
            .or_else(|| company.tckn.as_ref().map(|t| t.as_str().to_string()))
            .unwrap_or_default();

        Self {
            vkn_or_tckn,
            title: title.into(),
            tax_office: tax_office.into(),
            year,
            month,
            previous_carried_vat_try,
        }
    }
}

/// Monthly KDV-1 declaration summary.
///
/// Enforces Law No. 7491: payment-conditioned pending KDV-2 (`191.90` / `vat2_pending_try`)
/// is strictly excluded from `deductible_vat_try` and reported separately in
/// `excluded_pending_vat2_try` until actually paid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kdv1Summary {
    pub total_taxable_sales_try: Decimal,
    pub calculated_vat_try: Decimal,
    pub deductible_vat_try: Decimal,
    pub excluded_pending_vat2_try: Decimal,
    pub previous_carried_vat_try: Decimal,
    pub payable_vat_try: Decimal,
    pub carried_forward_vat_try: Decimal,
}

/// Monthly KDV-2 (Sorumlu Sıfatıyla KDV / Tevkifat) declaration summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kdv2Summary {
    pub withheld_vat_payable_try: Decimal,
    pub entry_count: usize,
}

/// Generated GİB BDP UTF-8 XML artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BdpXmlOutput {
    pub filename: String,
    pub xml: String,
}

/// Computes KDV-1 summary from TDHP double-entry journal vouchers.
///
/// - Memo accounts (`is_memo_account == true`, `950`/`951`) are strictly ignored.
/// - `600`/`601`/`602`/`610`/`611`/`612` feed `total_taxable_sales_try` (`credit - debit`).
/// - `391` / `391.*` feed `calculated_vat_try` (`credit - debit`).
/// - `191.90` / `191.90.*` (7491 Sayılı Kanun pending KDV-2) are EXCLUDED from
///   `deductible_vat_try` and tracked in `excluded_pending_vat2_try`.
/// - Regular `191` accounts (`191.01`, `191.10`, `191.20`, etc.) feed `deductible_vat_try`.
pub fn compute_kdv1_from_vouchers(
    entries: &[JournalEntry],
    info: &BdpTaxpayerInfo,
) -> Kdv1Summary {
    let mut total_taxable_sales = Decimal::ZERO;
    let mut calculated_vat = Decimal::ZERO;
    let mut deductible_vat = Decimal::ZERO;
    let mut excluded_pending_vat2 = Decimal::ZERO;

    for entry in entries {
        for line in &entry.lines {
            let code = line.account_code.trim();
            if line.is_memo_account || is_memo_account_code(code) {
                continue;
            }

            if is_sales_base_account(code) {
                total_taxable_sales += line.credit_try - line.debit_try;
            } else if is_calculated_vat_account(code) {
                calculated_vat += line.credit_try - line.debit_try;
            } else if is_pending_vat2_account(code) {
                excluded_pending_vat2 += line.debit_try - line.credit_try;
            } else if is_deductible_vat_account(code) {
                deductible_vat += line.debit_try - line.credit_try;
            }
        }
    }

    finalize_kdv1_summary(
        total_taxable_sales,
        calculated_vat,
        deductible_vat,
        excluded_pending_vat2,
        info.previous_carried_vat_try,
    )
}

/// Computes KDV-1 summary from İşletme Defteri / Serbest Meslek single-entry records.
///
/// Enforces Law No. 7491: `vat2_pending_try` is excluded from `deductible_vat_try`
/// and accumulated in `excluded_pending_vat2_try`.
pub fn compute_kdv1_from_single_entry(
    records: &[SingleEntryRecord],
    info: &BdpTaxpayerInfo,
) -> Kdv1Summary {
    let mut total_taxable_sales = Decimal::ZERO;
    let mut calculated_vat = Decimal::ZERO;
    let mut deductible_vat = Decimal::ZERO;
    let mut excluded_pending_vat2 = Decimal::ZERO;

    for record in records {
        match record.kind {
            SingleEntryKind::Income => {
                total_taxable_sales += record.net_deductible_try;
                calculated_vat += record.vat_deductible_try;
            }
            SingleEntryKind::Expense => {
                deductible_vat += record.vat_deductible_try;
                excluded_pending_vat2 += record.vat2_pending_try;
            }
        }
    }

    finalize_kdv1_summary(
        total_taxable_sales,
        calculated_vat,
        deductible_vat,
        excluded_pending_vat2,
        info.previous_carried_vat_try,
    )
}

/// Aggregates KDV-2 (`360.01` Sorumlu Sıfatıyla Ödenecek KDV) from TDHP journal vouchers.
///
/// Memo accounts (`is_memo_account == true`, `950`/`951`) are strictly ignored.
pub fn compute_kdv2_from_vouchers(entries: &[JournalEntry]) -> Kdv2Summary {
    let mut withheld_vat_payable = Decimal::ZERO;
    let mut entry_count = 0usize;

    for entry in entries {
        let mut entry_has_kdv2 = false;

        for line in &entry.lines {
            let code = line.account_code.trim();
            if line.is_memo_account || is_memo_account_code(code) {
                continue;
            }

            if is_kdv2_payable_account(code) {
                let net = line.credit_try - line.debit_try;
                if net != Decimal::ZERO {
                    withheld_vat_payable += net;
                    entry_has_kdv2 = true;
                }
            }
        }

        if entry_has_kdv2 {
            entry_count += 1;
        }
    }

    Kdv2Summary {
        withheld_vat_payable_try: withheld_vat_payable.max(Decimal::ZERO).round_dp(2),
        entry_count,
    }
}

/// Generates a GİB BDP-compatible UTF-8 KDV-1 XML declaration.
pub fn generate_gib_bdp_kdv1_xml(
    info: &BdpTaxpayerInfo,
    summary: &Kdv1Summary,
) -> Result<BdpXmlOutput, ExportError> {
    validate_taxpayer_info(info)?;

    let total_deductible =
        (summary.deductible_vat_try + summary.previous_carried_vat_try).round_dp(2);

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<beyanname kodVer=\"KDV1_35\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n\
  <genel>\n\
    <idari>\n\
      <vdKodu>{tax_office}</vdKodu>\n\
      <donem>\n\
        <tip>aylik</tip>\n\
        <yil>{year}</yil>\n\
        <ay>{month}</ay>\n\
      </donem>\n\
    </idari>\n\
    <mukellef>\n\
      <vergiNo>{vkn_or_tckn}</vergiNo>\n\
      <unvan>{title}</unvan>\n\
    </mukellef>\n\
  </genel>\n\
  <ozel>\n\
    <matrah>\n\
      <toplamMatrah>{total_taxable_sales}</toplamMatrah>\n\
      <hesaplananKdv>{calculated_vat}</hesaplananKdv>\n\
    </matrah>\n\
    <indirimler>\n\
      <oncekiDonemdenDevredenKdv>{previous_carried}</oncekiDonemdenDevredenKdv>\n\
      <buDonemeAitIndirilecekKdv>{deductible_vat}</buDonemeAitIndirilecekKdv>\n\
      <indirimlerToplami>{total_deductible}</indirimlerToplami>\n\
      <odenmedigiIcinHaricTutulanKdv2>{excluded_pending_vat2}</odenmedigiIcinHaricTutulanKdv2>\n\
    </indirimler>\n\
    <sonucHesaplari>\n\
      <odenecekKdv>{payable_vat}</odenecekKdv>\n\
      <sonrakiDonemeDevredenKdv>{carried_forward_vat}</sonrakiDonemeDevredenKdv>\n\
    </sonucHesaplari>\n\
  </ozel>\n\
</beyanname>\n",
        tax_office = escape_xml(info.tax_office.trim()),
        year = info.year,
        month = info.month,
        vkn_or_tckn = escape_xml(info.vkn_or_tckn.trim()),
        title = escape_xml(info.title.trim()),
        total_taxable_sales = format_try(summary.total_taxable_sales_try),
        calculated_vat = format_try(summary.calculated_vat_try),
        previous_carried = format_try(summary.previous_carried_vat_try),
        deductible_vat = format_try(summary.deductible_vat_try),
        total_deductible = format_try(total_deductible),
        excluded_pending_vat2 = format_try(summary.excluded_pending_vat2_try),
        payable_vat = format_try(summary.payable_vat_try),
        carried_forward_vat = format_try(summary.carried_forward_vat_try),
    );

    let filename = format!(
        "KDV1_{}_{:04}_{:02}.xml",
        sanitize_filename_token(&info.vkn_or_tckn),
        info.year,
        info.month
    );

    Ok(BdpXmlOutput { filename, xml })
}

/// Generates a GİB BDP-compatible UTF-8 KDV-2 XML declaration.
pub fn generate_gib_bdp_kdv2_xml(
    info: &BdpTaxpayerInfo,
    summary: &Kdv2Summary,
) -> Result<BdpXmlOutput, ExportError> {
    validate_taxpayer_info(info)?;

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<beyanname kodVer=\"KDV2_19\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n\
  <genel>\n\
    <idari>\n\
      <vdKodu>{tax_office}</vdKodu>\n\
      <donem>\n\
        <tip>aylik</tip>\n\
        <yil>{year}</yil>\n\
        <ay>{month}</ay>\n\
      </donem>\n\
    </idari>\n\
    <mukellef>\n\
      <vergiNo>{vkn_or_tckn}</vergiNo>\n\
      <unvan>{title}</unvan>\n\
    </mukellef>\n\
  </genel>\n\
  <ozel>\n\
    <vergiBildirimi>\n\
      <sorumluSifatiylaKdv>{withheld_vat}</sorumluSifatiylaKdv>\n\
      <islemAdedi>{entry_count}</islemAdedi>\n\
    </vergiBildirimi>\n\
  </ozel>\n\
</beyanname>\n",
        tax_office = escape_xml(info.tax_office.trim()),
        year = info.year,
        month = info.month,
        vkn_or_tckn = escape_xml(info.vkn_or_tckn.trim()),
        title = escape_xml(info.title.trim()),
        withheld_vat = format_try(summary.withheld_vat_payable_try),
        entry_count = summary.entry_count,
    );

    let filename = format!(
        "KDV2_{}_{:04}_{:02}.xml",
        sanitize_filename_token(&info.vkn_or_tckn),
        info.year,
        info.month
    );

    Ok(BdpXmlOutput { filename, xml })
}

fn finalize_kdv1_summary(
    total_taxable_sales: Decimal,
    calculated_vat: Decimal,
    deductible_vat: Decimal,
    excluded_pending_vat2: Decimal,
    previous_carried_vat: Decimal,
) -> Kdv1Summary {
    let total_taxable_sales_try = total_taxable_sales.max(Decimal::ZERO).round_dp(2);
    let calculated_vat_try = calculated_vat.max(Decimal::ZERO).round_dp(2);
    let deductible_vat_try = deductible_vat.max(Decimal::ZERO).round_dp(2);
    let excluded_pending_vat2_try = excluded_pending_vat2.max(Decimal::ZERO).round_dp(2);
    let previous_carried_vat_try = previous_carried_vat.max(Decimal::ZERO).round_dp(2);

    let total_deductible = deductible_vat_try + previous_carried_vat_try;
    let (payable_vat_try, carried_forward_vat_try) = if calculated_vat_try > total_deductible {
        ((calculated_vat_try - total_deductible).round_dp(2), Decimal::ZERO)
    } else {
        (Decimal::ZERO, (total_deductible - calculated_vat_try).round_dp(2))
    };

    Kdv1Summary {
        total_taxable_sales_try,
        calculated_vat_try,
        deductible_vat_try,
        excluded_pending_vat2_try,
        previous_carried_vat_try,
        payable_vat_try,
        carried_forward_vat_try,
    }
}

fn validate_taxpayer_info(info: &BdpTaxpayerInfo) -> Result<(), ExportError> {
    if info.vkn_or_tckn.trim().is_empty() {
        return Err(ExportError::InvalidBdpInput(
            "vkn_or_tckn cannot be empty".to_string(),
        ));
    }
    if info.title.trim().is_empty() {
        return Err(ExportError::InvalidBdpInput(
            "title cannot be empty".to_string(),
        ));
    }
    if !(1..=12).contains(&info.month) {
        return Err(ExportError::InvalidBdpInput(format!(
            "month must be between 1 and 12, got {}",
            info.month
        )));
    }
    Ok(())
}

fn is_memo_account_code(code: &str) -> bool {
    matches_account_prefix(code, "950") || matches_account_prefix(code, "951")
}

fn is_sales_base_account(code: &str) -> bool {
    matches_account_prefix(code, "600")
        || matches_account_prefix(code, "601")
        || matches_account_prefix(code, "602")
        || matches_account_prefix(code, "610")
        || matches_account_prefix(code, "611")
        || matches_account_prefix(code, "612")
}

fn is_calculated_vat_account(code: &str) -> bool {
    matches_account_prefix(code, "391")
}

fn is_pending_vat2_account(code: &str) -> bool {
    matches_account_prefix(code, "191.90")
}

fn is_deductible_vat_account(code: &str) -> bool {
    matches_account_prefix(code, "191") && !is_pending_vat2_account(code)
}

fn is_kdv2_payable_account(code: &str) -> bool {
    matches_account_prefix(code, "360.01")
}

fn matches_account_prefix(code: &str, prefix: &str) -> bool {
    code == prefix
        || code
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('.'))
}

fn escape_xml(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

fn format_try(value: Decimal) -> String {
    format!("{:.2}", value.round_dp(2))
}

fn sanitize_filename_token(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}
