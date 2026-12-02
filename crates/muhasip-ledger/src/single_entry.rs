use chrono::NaiveDate;
use muhasip_domain::{
    BookType, CompanyProfile, DocumentDirection, DocumentType, NormalizedDocument,
};
use muhasip_rules::{ClassifiedLine, ExpensePolicy};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::rounding::{round2, split_ratio_try};
use crate::LedgerError;

/// Income or expense side of a Turkish single-entry ledger (İşletme Defteri / Serbest Meslek Kazanç Defteri).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SingleEntryKind {
    Income,
    Expense,
}

/// GİB Defter-Beyan Sistemi category classification for single-entry records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DefterBeyanCategory {
    MalAlisi,
    GenelGider,
    AkaryakitGideri,
    KiraGideri,
    PersonelSgkGideri,
    MalSatisi,
    HizmetGeliri,
    SerbestMeslekKazanci,
    Iade,
}

/// Single line record in an İşletme Defteri or Serbest Meslek Kazanç Defteri.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SingleEntryRecord {
    pub id: Uuid,
    pub document_id: Uuid,
    pub book_type: BookType,
    pub kind: SingleEntryKind,
    pub category: DefterBeyanCategory,
    pub document_date: NaiveDate,
    pub record_date: NaiveDate,
    pub description: String,
    pub net_deductible_try: Decimal,
    pub vat_rate: Decimal,
    pub vat_deductible_try: Decimal,
    pub vat2_pending_try: Decimal,
    pub kkeg_try: Decimal,
    pub withholding_stopaj_try: Decimal,
    pub counterparty_vkn: Option<String>,
}

/// Outcome of attempting to book a document into a single-entry ledger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SingleEntryOutcome {
    Booked(Vec<SingleEntryRecord>),
    PendingCashSettlement { document_id: Uuid, reason: String },
}

/// Period-level summary for an İşletme Defteri or Serbest Meslek Kazanç Defteri.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SingleEntryPeriodSummary {
    pub total_income_try: Decimal,
    pub total_deductible_expense_try: Decimal,
    pub total_kkeg_try: Decimal,
    pub total_vat_output_try: Decimal,
    pub total_vat_input_try: Decimal,
    pub total_vat2_pending_try: Decimal,
    pub net_profit_try: Decimal,
}

/// Builds single-entry ledger records for `BookType::Isletme` (accrual basis) and
/// `BookType::SerbestMeslek` (cash basis per GVK md. 67).
///
/// Rejects `BookType::Bilanco` with `LedgerError::UnsupportedBookType`.
pub fn build_single_entry_records(
    doc: &NormalizedDocument,
    lines: &[ClassifiedLine],
    company: &CompanyProfile,
    posting_date: NaiveDate,
    payment_date: Option<NaiveDate>,
) -> Result<SingleEntryOutcome, LedgerError> {
    let record_date = match company.book_type {
        BookType::Bilanco => return Err(LedgerError::UnsupportedBookType(BookType::Bilanco)),
        BookType::Isletme => posting_date,
        BookType::SerbestMeslek => match payment_date {
            Some(cash_date) => cash_date,
            None => {
                return Ok(SingleEntryOutcome::PendingCashSettlement {
                    document_id: doc.id,
                    reason: "Serbest Meslek defteri tahsilat/ödeme esaslıdır (GVK md. 67); ödeme veya tahsilat tarihi girilmeden kaydedilemez.".to_string(),
                });
            }
        },
    };

    if lines.is_empty() {
        return Err(LedgerError::EmptyVoucher);
    }

    let fx_rate = resolve_fx_rate(doc)?;
    let mut records = Vec::with_capacity(lines.len());

    for line in lines {
        let base_try = to_try(line.line_extension_amount, fx_rate);
        let vat_try = to_try(line.vat_amount, fx_rate);
        let tevkifat_try = to_try(line.tevkifat_amount, fx_rate);
        let category = infer_defter_beyan_category(doc, line, company.book_type);

        let (kind, net_deductible_try, vat_deductible_try, vat2_pending_try, kkeg_try) =
            match doc.direction {
                DocumentDirection::Purchase | DocumentDirection::SaleReturn => {
                    let (base_ded, base_kkeg) = split_ratio_try(base_try, line.deductible_ratio);

                    let (vat_ded, vat_kkeg, vat2_pending) = if tevkifat_try > Decimal::ZERO {
                        let vendor_vat = (vat_try - tevkifat_try).max(Decimal::ZERO);
                        let (v_ded, v_kkeg) = split_ratio_try(vendor_vat, line.deductible_ratio);
                        let v2_pending = if line.vat2_pending_payment {
                            tevkifat_try
                        } else {
                            Decimal::ZERO
                        };
                        (v_ded, v_kkeg, v2_pending)
                    } else {
                        let (v_ded, v_kkeg) = split_ratio_try(vat_try, line.deductible_ratio);
                        (v_ded, v_kkeg, Decimal::ZERO)
                    };

                    (
                        SingleEntryKind::Expense,
                        base_ded,
                        vat_ded,
                        vat2_pending,
                        base_kkeg + vat_kkeg,
                    )
                }
                DocumentDirection::Sale | DocumentDirection::PurchaseReturn => {
                    let net_vat_output = (vat_try - tevkifat_try).max(Decimal::ZERO);
                    (
                        SingleEntryKind::Income,
                        base_try,
                        net_vat_output,
                        Decimal::ZERO,
                        Decimal::ZERO,
                    )
                }
            };

        records.push(SingleEntryRecord {
            id: Uuid::new_v4(),
            document_id: doc.id,
            book_type: company.book_type,
            kind,
            category,
            document_date: doc.document_date,
            record_date,
            description: line.description.clone(),
            net_deductible_try,
            vat_rate: line.vat_rate,
            vat_deductible_try,
            vat2_pending_try,
            kkeg_try,
            withholding_stopaj_try: Decimal::ZERO,
            counterparty_vkn: doc.counterparty_vkn.clone(),
        });
    }

    Ok(SingleEntryOutcome::Booked(records))
}

/// Aggregates a slice of `SingleEntryRecord`s into period totals for income, deductible expense,
/// KKEG, output/input VAT, pending KDV-2, and net profit (`total_income_try - total_deductible_expense_try`).
pub fn summarize_single_entry_period(records: &[SingleEntryRecord]) -> SingleEntryPeriodSummary {
    let mut total_income_try = Decimal::ZERO;
    let mut total_deductible_expense_try = Decimal::ZERO;
    let mut total_kkeg_try = Decimal::ZERO;
    let mut total_vat_output_try = Decimal::ZERO;
    let mut total_vat_input_try = Decimal::ZERO;
    let mut total_vat2_pending_try = Decimal::ZERO;

    for rec in records {
        match rec.kind {
            SingleEntryKind::Income => {
                total_income_try += rec.net_deductible_try;
                total_vat_output_try += rec.vat_deductible_try;
            }
            SingleEntryKind::Expense => {
                total_deductible_expense_try += rec.net_deductible_try;
                total_vat_input_try += rec.vat_deductible_try;
            }
        }
        total_kkeg_try += rec.kkeg_try;
        total_vat2_pending_try += rec.vat2_pending_try;
    }

    let net_profit_try = total_income_try - total_deductible_expense_try;

    SingleEntryPeriodSummary {
        total_income_try,
        total_deductible_expense_try,
        total_kkeg_try,
        total_vat_output_try,
        total_vat_input_try,
        total_vat2_pending_try,
        net_profit_try,
    }
}

fn resolve_fx_rate(doc: &NormalizedDocument) -> Result<Option<Decimal>, LedgerError> {
    if doc.currency.eq_ignore_ascii_case("TRY") {
        return Ok(None);
    }
    match doc.fx_rate {
        Some(rate) if rate > Decimal::ZERO => Ok(Some(rate)),
        _ => Err(LedgerError::MissingFxRate(doc.currency.clone())),
    }
}

fn to_try(amount: Decimal, fx_rate: Option<Decimal>) -> Decimal {
    match fx_rate {
        Some(rate) => round2(amount * rate),
        None => round2(amount),
    }
}

fn infer_defter_beyan_category(
    doc: &NormalizedDocument,
    line: &ClassifiedLine,
    book_type: BookType,
) -> DefterBeyanCategory {
    match doc.direction {
        DocumentDirection::SaleReturn | DocumentDirection::PurchaseReturn => {
            DefterBeyanCategory::Iade
        }
        DocumentDirection::Sale => match book_type {
            BookType::SerbestMeslek => DefterBeyanCategory::SerbestMeslekKazanci,
            BookType::Isletme | BookType::Bilanco => {
                let desc = line.description.to_lowercase();
                if line.target_account.starts_with("600.02")
                    || line.target_account.starts_with("602")
                    || desc.contains("hizmet")
                    || desc.contains("danışman")
                    || desc.contains("danisman")
                    || desc.contains("yazılım")
                    || desc.contains("yazilim")
                {
                    DefterBeyanCategory::HizmetGeliri
                } else {
                    DefterBeyanCategory::MalSatisi
                }
            }
        },
        DocumentDirection::Purchase => {
            let desc = line.description.to_lowercase();
            if doc.doc_type == DocumentType::RentReceipt
                || line.expense_policy == ExpensePolicy::PassengerCarRentCap
                || desc.contains("kira")
            {
                DefterBeyanCategory::KiraGideri
            } else if doc.doc_type == DocumentType::SgkAccrual
                || desc.contains("sgk")
                || desc.contains("personel")
                || desc.contains("maaş")
                || desc.contains("maas")
                || desc.contains("ücret")
                || desc.contains("ucret")
                || desc.contains("bordro")
            {
                DefterBeyanCategory::PersonelSgkGideri
            } else if line.target_account.starts_with("153")
                || line.target_account.starts_with("150")
            {
                DefterBeyanCategory::MalAlisi
            } else if desc.contains("akaryak")
                || desc.contains("motorin")
                || desc.contains("benzin")
                || desc.contains("lpg")
                || desc.contains("yakıt")
                || desc.contains("yakit")
                || line.target_account.starts_with("770.03")
                || line.target_account.starts_with("760.03")
            {
                DefterBeyanCategory::AkaryakitGideri
            } else {
                DefterBeyanCategory::GenelGider
            }
        }
    }
}
