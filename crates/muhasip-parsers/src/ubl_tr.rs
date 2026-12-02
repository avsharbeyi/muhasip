use std::str::FromStr;

use chrono::NaiveDate;
use muhasip_domain::{
    CompanyProfile, DocumentDirection, DocumentType, InvoiceLifecycleStatus, NormalizedDocument,
    NormalizedLine, PaymentMethod,
};
use quick_xml::events::Event;
use quick_xml::Reader;
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{decode_turkish_text, ParserError};

#[derive(Debug, Default)]
struct PartyInfo {
    ids: Vec<(Option<String>, String)>,
    party_name: Option<String>,
    first_name: Option<String>,
    family_name: Option<String>,
}

impl PartyInfo {
    fn select_tax_id(&self) -> Option<String> {
        // Prefer explicit VKN / TCKN schemeID attributes.
        for (scheme, val) in &self.ids {
            if let Some(s) = scheme {
                let upper = s.trim().to_ascii_uppercase();
                if (upper == "VKN" || upper == "TCKN") && !val.trim().is_empty() {
                    return Some(val.trim().to_string());
                }
            }
        }
        // Fallback: any 10- or 11-digit numeric identifier.
        for (_, val) in &self.ids {
            let trimmed = val.trim();
            if (trimmed.len() == 10 || trimmed.len() == 11)
                && trimmed.bytes().all(|b| b.is_ascii_digit())
            {
                return Some(trimmed.to_string());
            }
        }
        // Last resort: first non-empty ID.
        self.ids
            .iter()
            .map(|(_, v)| v.trim())
            .find(|v| !v.is_empty())
            .map(ToOwned::to_owned)
    }

    fn matches_company(&self, company: &CompanyProfile) -> bool {
        self.ids
            .iter()
            .any(|(_, val)| company.matches_tax_id(val))
    }

    fn display_name(&self) -> Option<String> {
        if let Some(name) = self.party_name.as_deref().map(str::trim) {
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
        let first = self.first_name.as_deref().map(str::trim).unwrap_or("");
        let family = self.family_name.as_deref().map(str::trim).unwrap_or("");
        match (first.is_empty(), family.is_empty()) {
            (false, false) => Some(format!("{first} {family}")),
            (false, true) => Some(first.to_string()),
            (true, false) => Some(family.to_string()),
            (true, true) => None,
        }
    }
}

#[derive(Debug, Default)]
struct RawTaxSubtotal {
    percent: Option<String>,
    tax_amount: Option<String>,
    tax_type_code: Option<String>,
    tax_scheme_name: Option<String>,
}

#[derive(Debug, Default)]
struct RawWithholdingSubtotal {
    percent: Option<String>,
    tax_amount: Option<String>,
}

#[derive(Debug, Default)]
struct RawInvoiceLine {
    id: Option<String>,
    description: Option<String>,
    quantity: Option<String>,
    unit_price: Option<String>,
    line_extension_amount: Option<String>,
    vat_rate: Decimal,
    vat_amount: Decimal,
    tevkifat_ratio: Option<(u8, u8)>,
    tevkifat_amount: Decimal,
    otv_amount: Decimal,
}

fn local_name(raw: &[u8]) -> &str {
    let s = std::str::from_utf8(raw).unwrap_or("");
    match s.rsplit_once(':') {
        Some((_, local)) => local,
        None => s,
    }
}

fn parse_decimal(value: &str, field: &str) -> Result<Decimal, ParserError> {
    let trimmed = value.trim();
    Decimal::from_str(trimmed)
        .map_err(|e| ParserError::XmlParse(format!("invalid decimal for {field} '{trimmed}': {e}")))
}

fn gcd(mut a: u8, mut b: u8) -> u8 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn tevkifat_percent_to_ratio(percent: Decimal) -> Option<(u8, u8)> {
    if percent <= Decimal::ZERO || percent > Decimal::from(100) {
        return None;
    }
    if percent.fract().is_zero() {
        let p: u8 = percent.trunc().try_into().ok()?;
        if p % 10 == 0 {
            return Some((p / 10, 10));
        }
        let g = gcd(p, 100);
        return Some((p / g, 100 / g));
    }
    None
}

fn is_otv_tax(tax_type_code: Option<&str>, tax_scheme_name: Option<&str>) -> bool {
    if let Some(code) = tax_type_code.map(str::trim) {
        if matches!(
            code,
            "0071" | "0073" | "0074" | "0075" | "0076" | "0077" | "9077"
        ) {
            return true;
        }
    }
    if let Some(name) = tax_scheme_name {
        let upper = name.to_uppercase();
        if upper.contains("OTV") || upper.contains("ÖTV") {
            return true;
        }
    }
    false
}

fn is_vat_tax(tax_type_code: Option<&str>, tax_scheme_name: Option<&str>) -> bool {
    if is_otv_tax(tax_type_code, tax_scheme_name) {
        return false;
    }
    match (
        tax_type_code.map(str::trim).filter(|s| !s.is_empty()),
        tax_scheme_name.map(str::trim).filter(|s| !s.is_empty()),
    ) {
        (Some("0015"), _) => true,
        (None, None) => true,
        (None, Some(name)) => {
            let upper = name.to_uppercase();
            upper.contains("KDV") || upper.contains("VAT")
        }
        (Some(_), Some(name)) => {
            let upper = name.to_uppercase();
            upper.contains("KDV") || upper.contains("VAT")
        }
        _ => false,
    }
}

fn format_expected_company_ids(company: &CompanyProfile) -> String {
    match (&company.vkn, &company.tckn) {
        (Some(v), Some(t)) => format!("{v}/{t}"),
        (Some(v), None) => v.as_str().to_string(),
        (None, Some(t)) => t.as_str().to_string(),
        (None, None) => String::new(),
    }
}

/// Parses a Turkish GİB UBL-TR XML invoice into a `NormalizedDocument`.
pub fn parse_ubl_tr_invoice(
    xml_bytes: &[u8],
    company: &CompanyProfile,
) -> Result<NormalizedDocument, ParserError> {
    let xml_text = decode_turkish_text(xml_bytes);
    let mut reader = Reader::from_str(&xml_text);
    reader.config_mut().trim_text(true);

    let mut path: Vec<String> = Vec::new();
    let mut text_buf = String::new();
    let mut current_scheme_id: Option<String> = None;

    let mut doc_no: Option<String> = None;
    let mut ettn: Option<String> = None;
    let mut issue_date: Option<String> = None;
    let mut invoice_type_code: Option<String> = None;
    let mut currency: Option<String> = None;
    let mut fx_rate_raw: Option<String> = None;
    let mut total_payable_raw: Option<String> = None;

    let mut supplier = PartyInfo::default();
    let mut customer = PartyInfo::default();

    let mut lines: Vec<NormalizedLine> = Vec::new();
    let mut current_line: Option<RawInvoiceLine> = None;
    let mut current_tax_sub: Option<RawTaxSubtotal> = None;
    let mut current_withholding_sub: Option<RawWithholdingSubtotal> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = local_name(e.name().as_ref()).to_string();
                text_buf.clear();

                current_scheme_id = None;
                for attr in e.attributes().flatten() {
                    if local_name(attr.key.as_ref()).eq_ignore_ascii_case("schemeID") {
                        if let Ok(val) = attr.unescape_value() {
                            current_scheme_id = Some(val.into_owned());
                        }
                    }
                }

                path.push(name);

                let p: Vec<&str> = path.iter().map(String::as_str).collect();
                match p.as_slice() {
                    ["Invoice", "InvoiceLine"] => {
                        current_line = Some(RawInvoiceLine::default());
                    }
                    ["Invoice", "InvoiceLine", "TaxTotal", "TaxSubtotal"] => {
                        current_tax_sub = Some(RawTaxSubtotal::default());
                    }
                    ["Invoice", "InvoiceLine", "WithholdingTaxTotal", "TaxSubtotal"] => {
                        current_withholding_sub = Some(RawWithholdingSubtotal::default());
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                let unescaped = e
                    .unescape()
                    .map_err(|err| ParserError::XmlParse(err.to_string()))?;
                text_buf.push_str(&unescaped);
            }
            Ok(Event::CData(e)) => {
                let s = std::str::from_utf8(e.as_ref())
                    .map_err(|err| ParserError::XmlParse(err.to_string()))?;
                text_buf.push_str(s);
            }
            Ok(Event::End(_)) => {
                let val = text_buf.trim().to_string();
                let p: Vec<&str> = path.iter().map(String::as_str).collect();

                match p.as_slice() {
                    ["Invoice", "ID"] if !val.is_empty() => doc_no = Some(val),
                    ["Invoice", "UUID"] if !val.is_empty() => ettn = Some(val),
                    ["Invoice", "IssueDate"] if !val.is_empty() => issue_date = Some(val),
                    ["Invoice", "InvoiceTypeCode"] if !val.is_empty() => {
                        invoice_type_code = Some(val)
                    }
                    ["Invoice", "DocumentCurrencyCode"] if !val.is_empty() => currency = Some(val),
                    ["Invoice", "PricingExchangeRate", "CalculationRate"] if !val.is_empty() => {
                        fx_rate_raw = Some(val)
                    }
                    ["Invoice", "LegalMonetaryTotal", "PayableAmount"] if !val.is_empty() => {
                        total_payable_raw = Some(val)
                    }

                    // Supplier Party
                    ["Invoice", "AccountingSupplierParty", "Party", "PartyIdentification", "ID"]
                        if !val.is_empty() =>
                    {
                        supplier.ids.push((current_scheme_id.take(), val));
                    }
                    ["Invoice", "AccountingSupplierParty", "Party", "PartyName", "Name"]
                        if !val.is_empty() =>
                    {
                        supplier.party_name = Some(val);
                    }
                    ["Invoice", "AccountingSupplierParty", "Party", "Person", "FirstName"]
                        if !val.is_empty() =>
                    {
                        supplier.first_name = Some(val);
                    }
                    ["Invoice", "AccountingSupplierParty", "Party", "Person", "FamilyName"]
                        if !val.is_empty() =>
                    {
                        supplier.family_name = Some(val);
                    }

                    // Customer Party
                    ["Invoice", "AccountingCustomerParty", "Party", "PartyIdentification", "ID"]
                        if !val.is_empty() =>
                    {
                        customer.ids.push((current_scheme_id.take(), val));
                    }
                    ["Invoice", "AccountingCustomerParty", "Party", "PartyName", "Name"]
                        if !val.is_empty() =>
                    {
                        customer.party_name = Some(val);
                    }
                    ["Invoice", "AccountingCustomerParty", "Party", "Person", "FirstName"]
                        if !val.is_empty() =>
                    {
                        customer.first_name = Some(val);
                    }
                    ["Invoice", "AccountingCustomerParty", "Party", "Person", "FamilyName"]
                        if !val.is_empty() =>
                    {
                        customer.family_name = Some(val);
                    }

                    // InvoiceLine fields
                    ["Invoice", "InvoiceLine", "ID"] => {
                        if let Some(line) = current_line.as_mut() {
                            line.id = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "InvoicedQuantity"] => {
                        if let Some(line) = current_line.as_mut() {
                            line.quantity = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "LineExtensionAmount"] => {
                        if let Some(line) = current_line.as_mut() {
                            line.line_extension_amount = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "Item", "Name"] => {
                        if let Some(line) = current_line.as_mut() {
                            line.description = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "Price", "PriceAmount"] => {
                        if let Some(line) = current_line.as_mut() {
                            line.unit_price = Some(val);
                        }
                    }

                    // InvoiceLine -> TaxTotal -> TaxSubtotal
                    ["Invoice", "InvoiceLine", "TaxTotal", "TaxSubtotal", "TaxAmount"] => {
                        if let Some(sub) = current_tax_sub.as_mut() {
                            sub.tax_amount = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "TaxTotal", "TaxSubtotal", "Percent"] => {
                        if let Some(sub) = current_tax_sub.as_mut() {
                            sub.percent = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "TaxTotal", "TaxSubtotal", "TaxCategory", "TaxScheme", "TaxTypeCode"] =>
                    {
                        if let Some(sub) = current_tax_sub.as_mut() {
                            sub.tax_type_code = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "TaxTotal", "TaxSubtotal", "TaxCategory", "TaxScheme", "Name"] =>
                    {
                        if let Some(sub) = current_tax_sub.as_mut() {
                            sub.tax_scheme_name = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "TaxTotal", "TaxSubtotal"] => {
                        if let (Some(line), Some(sub)) =
                            (current_line.as_mut(), current_tax_sub.take())
                        {
                            let tax_amount = match sub.tax_amount.as_deref() {
                                Some(s) if !s.is_empty() => parse_decimal(s, "TaxAmount")?,
                                _ => Decimal::ZERO,
                            };
                            if is_otv_tax(
                                sub.tax_type_code.as_deref(),
                                sub.tax_scheme_name.as_deref(),
                            ) {
                                line.otv_amount += tax_amount;
                            } else if is_vat_tax(
                                sub.tax_type_code.as_deref(),
                                sub.tax_scheme_name.as_deref(),
                            ) {
                                if let Some(pct_str) = sub.percent.as_deref() {
                                    if !pct_str.is_empty() {
                                        let pct = parse_decimal(pct_str, "Percent")?;
                                        line.vat_rate = pct / Decimal::from(100);
                                    }
                                }
                                line.vat_amount += tax_amount;
                            }
                        }
                    }

                    // InvoiceLine -> WithholdingTaxTotal -> TaxSubtotal
                    ["Invoice", "InvoiceLine", "WithholdingTaxTotal", "TaxSubtotal", "TaxAmount"] =>
                    {
                        if let Some(sub) = current_withholding_sub.as_mut() {
                            sub.tax_amount = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "WithholdingTaxTotal", "TaxSubtotal", "Percent"] => {
                        if let Some(sub) = current_withholding_sub.as_mut() {
                            sub.percent = Some(val);
                        }
                    }
                    ["Invoice", "InvoiceLine", "WithholdingTaxTotal", "TaxSubtotal"] => {
                        if let (Some(line), Some(sub)) =
                            (current_line.as_mut(), current_withholding_sub.take())
                        {
                            let tax_amount = match sub.tax_amount.as_deref() {
                                Some(s) if !s.is_empty() => {
                                    parse_decimal(s, "WithholdingTaxAmount")?
                                }
                                _ => Decimal::ZERO,
                            };
                            line.tevkifat_amount += tax_amount;
                            if let Some(pct_str) = sub.percent.as_deref() {
                                if !pct_str.is_empty() {
                                    let pct = parse_decimal(pct_str, "WithholdingPercent")?;
                                    line.tevkifat_ratio = tevkifat_percent_to_ratio(pct);
                                }
                            }
                        }
                    }

                    // Finalize InvoiceLine
                    ["Invoice", "InvoiceLine"] => {
                        if let Some(raw) = current_line.take() {
                            let fallback_no = (lines.len() + 1) as u32;
                            let line_no = raw
                                .id
                                .as_deref()
                                .and_then(|s| s.parse::<u32>().ok())
                                .unwrap_or(fallback_no);
                            let quantity = match raw.quantity.as_deref() {
                                Some(s) if !s.is_empty() => parse_decimal(s, "InvoicedQuantity")?,
                                _ => Decimal::ONE,
                            };
                            let unit_price = match raw.unit_price.as_deref() {
                                Some(s) if !s.is_empty() => parse_decimal(s, "PriceAmount")?,
                                _ => Decimal::ZERO,
                            };
                            let line_extension_amount = match raw.line_extension_amount.as_deref() {
                                Some(s) if !s.is_empty() => {
                                    parse_decimal(s, "LineExtensionAmount")?
                                }
                                _ => Decimal::ZERO,
                            };

                            lines.push(NormalizedLine {
                                line_no,
                                description: raw.description.unwrap_or_default(),
                                quantity,
                                unit_price,
                                line_extension_amount,
                                vat_rate: raw.vat_rate,
                                vat_amount: raw.vat_amount,
                                tevkifat_ratio: raw.tevkifat_ratio,
                                tevkifat_amount: raw.tevkifat_amount,
                                otv_amount: raw.otv_amount,
                                is_passenger_car_related: false,
                            });
                        }
                    }

                    _ => {}
                }

                text_buf.clear();
                path.pop();
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(ParserError::XmlParse(err.to_string())),
            _ => {}
        }
    }

    let issue_date_str =
        issue_date.ok_or_else(|| ParserError::MissingField("IssueDate".to_string()))?;
    let document_date = NaiveDate::parse_from_str(&issue_date_str, "%Y-%m-%d").map_err(|e| {
        ParserError::XmlParse(format!("invalid IssueDate '{issue_date_str}': {e}"))
    })?;

    let total_payable_str =
        total_payable_raw.ok_or_else(|| ParserError::MissingField("PayableAmount".to_string()))?;
    let total_payable = parse_decimal(&total_payable_str, "PayableAmount")?;

    let fx_rate = match fx_rate_raw.as_deref() {
        Some(s) if !s.is_empty() => Some(parse_decimal(s, "CalculationRate")?),
        _ => None,
    };

    let is_return = invoice_type_code
        .as_deref()
        .map(|s| s.trim().eq_ignore_ascii_case("IADE"))
        .unwrap_or(false);

    let (direction, counterparty_vkn, counterparty_name) = if supplier.matches_company(company) {
        let dir = if is_return {
            DocumentDirection::SaleReturn
        } else {
            DocumentDirection::Sale
        };
        (dir, customer.select_tax_id(), customer.display_name())
    } else if customer.matches_company(company) {
        let dir = if is_return {
            DocumentDirection::PurchaseReturn
        } else {
            DocumentDirection::Purchase
        };
        (dir, supplier.select_tax_id(), supplier.display_name())
    } else {
        let found = format!(
            "supplier={}, customer={}",
            supplier.select_tax_id().as_deref().unwrap_or("none"),
            customer.select_tax_id().as_deref().unwrap_or("none"),
        );
        return Err(ParserError::WrongCompanyVkn {
            expected: format_expected_company_ids(company),
            found,
        });
    };

    Ok(NormalizedDocument {
        id: Uuid::new_v4(),
        ettn,
        doc_no,
        doc_type: DocumentType::UblInvoice,
        document_date,
        direction,
        lifecycle_status: InvoiceLifecycleStatus::Active,
        payment_method: PaymentMethod::OpenAccount,
        currency: currency.unwrap_or_else(|| "TRY".to_string()),
        fx_rate,
        counterparty_vkn,
        counterparty_name,
        lines,
        total_payable,
    })
}
