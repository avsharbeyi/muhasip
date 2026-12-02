use encoding_rs::WINDOWS_1254;
use muhasip_ledger::{DefterBeyanCategory, SingleEntryKind, SingleEntryRecord};
use rust_decimal::Decimal;

use crate::ExportError;

const LUCA_ISLETME_HEADERS: [&str; 10] = [
    "BelgeTarihi",
    "KayitTarihi",
    "Tur",
    "Kategori",
    "Aciklama",
    "Matrah",
    "KdvOrani",
    "KdvTutari",
    "Kkeg",
    "CariVkn",
];

/// Exports İşletme Defteri / Serbest Meslek single-entry records as a semicolon-delimited
/// Windows-1254 (CP1254) CSV compatible with Turkish Luca İşletme import.
pub fn export_luca_isletme_csv_cp1254(
    records: &[SingleEntryRecord],
) -> Result<Vec<u8>, ExportError> {
    if records.is_empty() {
        return Err(ExportError::NoEntriesToExport);
    }

    let mut csv = String::new();
    csv.push_str(&LUCA_ISLETME_HEADERS.join(";"));
    csv.push_str("\r\n");

    for rec in records {
        let belge_tarihi = rec.document_date.format("%d.%m.%Y").to_string();
        let kayit_tarihi = rec.record_date.format("%d.%m.%Y").to_string();
        let tur = match rec.kind {
            SingleEntryKind::Income => "GELIR",
            SingleEntryKind::Expense => "GIDER",
        };
        let kategori = category_code(rec.category);
        let aciklama = escape_csv_field(&rec.description);
        let matrah = format_decimal_2(rec.net_deductible_try);
        let kdv_orani = format_decimal_2(rec.vat_rate);
        let kdv_tutari = format_decimal_2(rec.vat_deductible_try);
        let kkeg = format_decimal_2(rec.kkeg_try);
        let cari_vkn = escape_csv_field(rec.counterparty_vkn.as_deref().unwrap_or(""));

        let fields = [
            belge_tarihi,
            kayit_tarihi,
            tur.to_string(),
            kategori.to_string(),
            aciklama,
            matrah,
            kdv_orani,
            kdv_tutari,
            kkeg,
            cari_vkn,
        ];
        csv.push_str(&fields.join(";"));
        csv.push_str("\r\n");
    }

    let (encoded, _, _) = WINDOWS_1254.encode(&csv);
    Ok(encoded.into_owned())
}

fn category_code(category: DefterBeyanCategory) -> &'static str {
    match category {
        DefterBeyanCategory::MalAlisi => "MAL_ALISI",
        DefterBeyanCategory::GenelGider => "GENEL_GIDER",
        DefterBeyanCategory::AkaryakitGideri => "AKARYAKIT_GIDERI",
        DefterBeyanCategory::KiraGideri => "KIRA_GIDERI",
        DefterBeyanCategory::PersonelSgkGideri => "PERSONEL_SGK_GIDERI",
        DefterBeyanCategory::MalSatisi => "MAL_SATISI",
        DefterBeyanCategory::HizmetGeliri => "HIZMET_GELIRI",
        DefterBeyanCategory::SerbestMeslekKazanci => "SERBEST_MESLEK_KAZANCI",
        DefterBeyanCategory::Iade => "IADE",
    }
}

fn format_decimal_2(value: Decimal) -> String {
    format!("{:.2}", value.round_dp(2))
}

fn escape_csv_field(value: &str) -> String {
    if value.contains(';') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}
