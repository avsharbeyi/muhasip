use std::io::Cursor;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;
use chrono::{NaiveDate, Utc};
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat};
use muhasip_domain::{
    DocumentDirection, DocumentType, InvoiceLifecycleStatus, NormalizedDocument, NormalizedLine,
    PaymentMethod,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::state::AppState;

const DEFAULT_VISION_MODEL: &str = "gemma4:e4b";
const DEFAULT_TEXT_MODEL: &str = "smmm-gemma:fast";
const DEFAULT_POLL_INTERVAL_MS: u64 = 1500;
const MAX_TEXT_CHARS: usize = 16_000;

const TURKISH_ACCOUNTING_SYSTEM_PROMPT: &str = "\
Sen Türkiye VUK ve Tek Düzen Hesap Planı (TDHP) konusunda uzman bir yazarkasa (ÖKC) fişi ve fatura ayrıştırıcısısın. \
Yalnızca geçerli JSON döndür, markdown açıklama ekleme. \
KESİN KURALLAR: \
1) Verilen metin TEK BİR FİŞTİR (üstte ÖKC mali fiş, altta onun banka POS slibi 'SATIŞ / MÜŞTERİ NÜSHASI' olabilir). POS slibini ASLA ikinci bir fiş olarak ayırma! receipts dizisinde SADECE 1 eleman döndür. \
2) counterparty_name = Fişin EN ÜSTÜNDEKİ satıcı firma/işletme ünvanıdır (ör. 'ÇELİK KARACA GIDA İNŞ. VE TİC. LTD. ŞTİ.', 'ESPRESSOLAB', 'MEŞHUR SARIYER BÖREKÇİSİ', 'ECE ECZANESİ', 'BİM BİRLEŞİK MAĞAZALAR A.Ş.'). ASLA kasiyer adını ('Kullanıcı: Deniz'), müşteri adını ('MÜŞTERİ:'), banka adını ('TEB/GARANTİ/AKBANK'), adres satırını, ürün adını veya 'MÜŞTERİ NÜSHASI' yazısını satıcı adı yapma! \
3) total_payable = Fişteki TOPLAM (KDV DAHİL büyük tutar). TOPKDV satırını ASLA total_payable yapma! \
4) top_kdv = Fişteki TOPKDV / TOPLAM KDV tutarı. \
5) doc_no = FİŞ NO veya Fatura No (en alttaki MF/2C/FT/SD cihaz sicil numarasını veya POS BATCH/ONAY numarasını alma). \
6) counterparty_vkn = VD: veya VKN: yanındaki 10 veya 11 haneli numara (sokak/kapı numarasını alma). \
7) document_date = YYYY-MM-DD formatında fiş tarihi (örn. 20/11/2026 -> 2026-11-20, 13/11/26 -> 2026-11-13). \
8) Türkçe tutarlardaki nokta binlik ayırıcı, virgül ondalıktır (*7.415,00 -> 7415.00, *602,00 -> 602.00, *54,73 -> 54.73). \
9) Karışık KDV'li uzun market fişlerinde altta KDV özet tablosu (MATRAH / KDV TUTAR / KDV DAHİL) varsa her KDV oranı (%1, %10, %20) için tek bir özet satır çıkar; yoksa fişteki kalemlerin KDV DAHİL tutarını gross_amount ve KDV oranını vat_rate (0.01, 0.10, 0.20) olarak yaz. \
10) Akaryakıt, otopark, yedek parça, oto bakım gideri ise is_passenger_car_related: true yap; yiyecek/içecek/eczane/market/baskı ise false yap. \
Şema: {\"receipts\": [{\"doc_no\": string|null, \"document_date\": \"YYYY-MM-DD\"|null, \"counterparty_vkn\": string|null, \
\"counterparty_name\": string|null, \"currency\": \"TRY\", \"payment_method\": \"cash\"|\"open_account\"|\"company_card\"|\"bank\", \
\"total_payable\": number|null, \"top_kdv\": number|null, \"lines\": [{\"description\": string, \"gross_amount\": number, \"vat_rate\": number, \
\"is_passenger_car_related\": boolean}]}]}";

/// Configuration for the built-in native Rust Ollama Vision/Text OCR worker.
#[derive(Debug, Clone)]
pub struct OllamaOcrConfig {
    pub base_url: String,
    pub vision_model: String,
    pub text_model: String,
    pub detect_model: Option<String>,
    pub poll_interval_ms: u64,
}

impl OllamaOcrConfig {
    /// Loads [`OllamaOcrConfig`] from environment variables.
    ///
    /// Returns `None` when `OLLAMA_BASE_URL` is unset or blank so the built-in worker
    /// stays disabled unless explicitly configured.
    pub fn from_env() -> Option<Self> {
        let base_url = std::env::var("OLLAMA_BASE_URL")
            .ok()
            .map(|v| v.trim().trim_end_matches('/').to_string())
            .filter(|v| !v.is_empty())?;

        let vision_model = std::env::var("OLLAMA_VISION_MODEL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| DEFAULT_VISION_MODEL.to_string());

        let text_model = std::env::var("OLLAMA_TEXT_MODEL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| DEFAULT_TEXT_MODEL.to_string());

        let detect_model = std::env::var("OLLAMA_DETECT_MODEL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let poll_interval_ms = std::env::var("OLLAMA_POLL_INTERVAL_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|&ms| ms > 0)
            .unwrap_or(DEFAULT_POLL_INTERVAL_MS);

        Some(Self {
            base_url,
            vision_model,
            text_model,
            detect_model,
            poll_interval_ms,
        })
    }
}

/// Single line item extracted from a Turkish receipt or invoice by Ollama Vision/Text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedLineJson {
    pub description: String,
    #[serde(default)]
    pub gross_amount: Option<Decimal>,
    #[serde(default)]
    pub net_amount: Decimal,
    #[serde(default)]
    pub vat_rate: Decimal,
    #[serde(default)]
    pub vat_amount: Decimal,
    #[serde(default)]
    pub is_passenger_car_related: Option<bool>,
}

/// Structured Turkish receipt/invoice payload returned by Ollama Vision/Text OCR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedReceiptJson {
    #[serde(default)]
    pub doc_no: Option<String>,
    #[serde(default)]
    pub document_date: Option<String>,
    #[serde(default)]
    pub counterparty_vkn: Option<String>,
    #[serde(default)]
    pub counterparty_name: Option<String>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub payment_method: Option<String>,
    #[serde(default)]
    pub total_payable: Option<Decimal>,
    #[serde(default)]
    pub top_kdv: Option<Decimal>,
    #[serde(default)]
    pub lines: Vec<ExtractedLineJson>,
}

/// Wrapper envelope returned when a photo or document contains 1 or more receipts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedReceiptsEnvelope {
    pub receipts: Vec<ExtractedReceiptJson>,
}

/// Strips optional Markdown code fences (`` ```json ... ``` ``) and parses one or more [`ExtractedReceiptJson`].
pub fn parse_ollama_receipts_payload(raw: &str) -> Result<Vec<ExtractedReceiptJson>, String> {
    let trimmed = raw.trim();
    let cleaned = strip_markdown_fences(trimmed);
    if let Ok(env) = serde_json::from_str::<ExtractedReceiptsEnvelope>(cleaned) {
        let non_empty: Vec<ExtractedReceiptJson> = env
            .receipts
            .into_iter()
            .filter(|r| !r.lines.is_empty())
            .collect();
        if !non_empty.is_empty() {
            return Ok(non_empty);
        }
    }
    if let Ok(arr) = serde_json::from_str::<Vec<ExtractedReceiptJson>>(cleaned) {
        let non_empty: Vec<ExtractedReceiptJson> =
            arr.into_iter().filter(|r| !r.lines.is_empty()).collect();
        if !non_empty.is_empty() {
            return Ok(non_empty);
        }
    }
    serde_json::from_str::<ExtractedReceiptJson>(cleaned)
        .map(|single| vec![single])
        .map_err(|e| {
            let preview: String = cleaned.chars().take(300).collect();
            format!("failed to parse Ollama receipt JSON: {e} (raw preview: {preview:?})")
        })
}

/// Strips optional Markdown code fences (`` ```json ... ``` ``) and parses a single [`ExtractedReceiptJson`].
pub fn parse_ollama_json_payload(raw: &str) -> Result<ExtractedReceiptJson, String> {
    parse_ollama_receipts_payload(raw)?
        .into_iter()
        .next()
        .ok_or_else(|| "Ollama receipt JSON contained no receipts".to_string())
}

fn strip_markdown_fences(input: &str) -> &str {
    let trimmed = input.trim();
    if let Some(after_open) = trimmed.strip_prefix("```") {
        let after_lang = match after_open.find('\n') {
            Some(idx) => &after_open[idx + 1..],
            None => after_open,
        };
        let without_close = after_lang
            .trim_end()
            .strip_suffix("```")
            .unwrap_or(after_lang);
        return without_close.trim();
    }
    trimmed
}

/// Converts an [`ExtractedReceiptJson`] into a domain [`NormalizedDocument`].
pub fn extracted_to_normalized_document(
    doc_id: Uuid,
    extracted: &ExtractedReceiptJson,
) -> NormalizedDocument {
    let document_date = extracted
        .document_date
        .as_deref()
        .and_then(parse_turkish_or_iso_date)
        .unwrap_or_else(|| Utc::now().date_naive());

    let currency = extracted
        .currency
        .as_deref()
        .map(|c| c.trim().to_ascii_uppercase())
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "TRY".to_string());

    let payment_method = parse_payment_method(extracted.payment_method.as_deref());

    let single_line = extracted.lines.len() == 1;
    let top_kdv = extracted.top_kdv.filter(|&v| v > Decimal::ZERO);

    let mut computed_total = Decimal::ZERO;
    let lines: Vec<NormalizedLine> = extracted
        .lines
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            let normalized_vat_rate = if line.vat_rate > Decimal::ONE {
                line.vat_rate / Decimal::from(100)
            } else {
                line.vat_rate
            };

            let (net_amount, vat_amount) = if let Some(gross) =
                line.gross_amount.filter(|&g| g > Decimal::ZERO)
            {
                if single_line {
                    if let Some(kdv) = top_kdv.filter(|&k| k < gross) {
                        (gross - kdv, kdv)
                    } else if normalized_vat_rate > Decimal::ZERO {
                        let net = (gross / (Decimal::ONE + normalized_vat_rate)).round_dp(2);
                        (net, gross - net)
                    } else {
                        (gross, Decimal::ZERO)
                    }
                } else if normalized_vat_rate > Decimal::ZERO {
                    let net = (gross / (Decimal::ONE + normalized_vat_rate)).round_dp(2);
                    (net, gross - net)
                } else {
                    (gross, Decimal::ZERO)
                }
            } else {
                (line.net_amount, line.vat_amount)
            };

            let desc_trimmed = line.description.trim().to_string();
            let is_car = line.is_passenger_car_related.unwrap_or(false)
                || is_turkish_passenger_car_keyword(&desc_trimmed);

            computed_total += net_amount + vat_amount;
            NormalizedLine {
                line_no: (idx + 1) as u32,
                description: desc_trimmed,
                quantity: Decimal::ONE,
                unit_price: net_amount,
                line_extension_amount: net_amount,
                vat_rate: normalized_vat_rate,
                vat_amount,
                tevkifat_ratio: None,
                tevkifat_amount: Decimal::ZERO,
                otv_amount: Decimal::ZERO,
                is_passenger_car_related: is_car,
            }
        })
        .collect();

    let total_payable = extracted
        .total_payable
        .filter(|&v| v > Decimal::ZERO)
        .unwrap_or(computed_total);

    let valid_vkn = extracted
        .counterparty_vkn
        .as_deref()
        .map(|s| s.chars().filter(|c| c.is_ascii_digit()).collect::<String>())
        .filter(|digits| digits.len() == 10 || digits.len() == 11);

    NormalizedDocument {
        id: doc_id,
        ettn: None,
        doc_no: extracted
            .doc_no
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string),
        doc_type: DocumentType::OkcReceipt,
        document_date,
        direction: DocumentDirection::Purchase,
        lifecycle_status: InvoiceLifecycleStatus::Active,
        payment_method,
        currency,
        fx_rate: None,
        counterparty_vkn: valid_vkn,
        counterparty_name: extracted
            .counterparty_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string),
        lines,
        total_payable,
    }
}

fn is_turkish_passenger_car_keyword(desc: &str) -> bool {
    let upper = desc.to_uppercase();
    [
        "YEDEK PAR",
        "YED.PAR",
        "YED. PAR",
        "AKARYAKIT",
        "MOTORIN",
        "MOTORİN",
        "BENZIN",
        "BENZİN",
        "OTOPARK",
        "LASTIK",
        "LASTİK",
        "OTO BAKIM",
        "OTO YIKAMA",
    ]
    .iter()
    .any(|kw| upper.contains(kw))
}

fn parse_turkish_or_iso_date(raw: &str) -> Option<NaiveDate> {
    let trimmed = raw.trim();
    NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
        .or_else(|_| NaiveDate::parse_from_str(trimmed, "%d.%m.%Y"))
        .or_else(|_| NaiveDate::parse_from_str(trimmed, "%d/%m/%Y"))
        .ok()
}

fn parse_payment_method(raw: Option<&str>) -> PaymentMethod {
    let Some(val) = raw else {
        return PaymentMethod::Cash;
    };
    match val.trim().to_ascii_lowercase().as_str() {
        "open_account" | "openaccount" | "vadeli" | "acik_hesap" | "açık hesap" | "cari" => {
            PaymentMethod::OpenAccount
        }
        "company_card" | "companycard" | "kredi_karti" | "kredi kartı" | "kart" => {
            PaymentMethod::CompanyCard
        }
        "bank" | "banka" | "havale" | "eft" => PaymentMethod::Bank,
        "partner_account" | "ortaklar" => PaymentMethod::PartnerAccount,
        _ => PaymentMethod::Cash,
    }
}

fn file_extension_lower(filename: &str) -> String {
    filename
        .rsplit('.')
        .next()
        .map(|ext| ext.trim().to_ascii_lowercase())
        .unwrap_or_default()
}

fn decode_text_fallback(bytes: &[u8]) -> String {
    let decoded = match std::str::from_utf8(bytes) {
        Ok(utf8) => utf8.to_string(),
        Err(_) => {
            let (cow, _, _) = encoding_rs::WINDOWS_1254.decode(bytes);
            cow.into_owned()
        }
    };

    let filtered: String = decoded
        .chars()
        .filter(|&c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
        .take(MAX_TEXT_CHARS)
        .collect();
    filtered
}

async fn send_ollama_chat(
    client: &reqwest::Client,
    endpoint: &str,
    request_body: &serde_json::Value,
) -> Result<String, String> {
    let response = client
        .post(endpoint)
        .json(request_body)
        .send()
        .await
        .map_err(|e| format!("Ollama HTTP request to {endpoint} failed: {e}"))?;

    let status = response.status();
    if !status.is_success() {
        let err_body = response.text().await.unwrap_or_default();
        return Err(format!("Ollama returned HTTP {status}: {err_body}"));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("failed to decode Ollama response JSON: {e}"))?;

    body.get("message")
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .map(ToString::to_string)
        .ok_or_else(|| "Ollama response missing message.content string".to_string())
}

#[derive(Debug, Deserialize)]
struct DetectedBoxItem {
    box_2d: [f64; 4],
}

#[derive(Debug, Deserialize)]
struct DetectedBoxesEnvelope {
    receipts: Vec<DetectedBoxItem>,
}

fn encode_jpeg_bytes(img: &DynamicImage) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Jpeg)
        .map_err(|e| format!("JPEG encode failed: {e}"))?;
    Ok(buf.into_inner())
}

fn resize_max_dim(img: &DynamicImage, max_dim: u32) -> DynamicImage {
    let (w, h) = (img.width(), img.height());
    let largest = w.max(h);
    if largest <= max_dim {
        return img.clone();
    }
    let scale = max_dim as f64 / largest as f64;
    let nw = ((w as f64 * scale).round() as u32).max(1);
    let nh = ((h as f64 * scale).round() as u32).max(1);
    img.resize(nw, nh, FilterType::Triangle)
}

/// Detects individual receipt crops for wide multi-receipt photos using `cfg.detect_model`
/// (e.g. `qwen2.5vl:7b` with `keep_alive: 0` so VRAM is immediately freed for `glm-ocr`).
/// For portrait / single-receipt photos, returns the single resized image directly (~0ms overhead).
async fn prepare_receipt_crops(
    client: &reqwest::Client,
    endpoint: &str,
    cfg: &OllamaOcrConfig,
    file_bytes: &[u8],
    filename: &str,
) -> Vec<Vec<u8>> {
    let Ok(orig) = image::load_from_memory(file_bytes) else {
        return vec![file_bytes.to_vec()];
    };
    let (w, h) = (orig.width(), orig.height());
    let is_wide_multi = w > (h * 115 / 100);

    let Some(detect_model) = cfg.detect_model.as_deref() else {
        let resized = resize_max_dim(&orig, 1400);
        return vec![encode_jpeg_bytes(&resized).unwrap_or_else(|_| file_bytes.to_vec())];
    };

    if !is_wide_multi {
        let resized = resize_max_dim(&orig, 1400);
        return vec![encode_jpeg_bytes(&resized).unwrap_or_else(|_| file_bytes.to_vec())];
    }

    // Wide/landscape photo: ask detect_model on a 768px thumbnail for receipt bounding boxes.
    let thumb = resize_max_dim(&orig, 768);
    let (tw, th) = (thumb.width() as f64, thumb.height() as f64);
    let Ok(thumb_bytes) = encode_jpeg_bytes(&thumb) else {
        return vec![file_bytes.to_vec()];
    };
    let detect_body = json!({
        "model": detect_model,
        "stream": false,
        "keep_alive": 0,
        "format": "json",
        "options": {
            "temperature": 0,
            "num_ctx": 4096,
            "num_predict": 1024
        },
        "messages": [
            {
                "role": "user",
                "content": format!(
                    "Locate every paper receipt or invoice in this {tw}x{th} image. \
                     Return JSON only: {{\"receipts\": [{{\"box_2d\": [x1, y1, x2, y2]}}]}} \
                     using pixel coordinates (x1=left, y1=top, x2=right, y2=bottom), ordered left to right."
                ),
                "images": [BASE64_STANDARD.encode(&thumb_bytes)]
            }
        ]
    });

    let boxes = match send_ollama_chat(client, endpoint, &detect_body).await {
        Ok(raw) => {
            let cleaned = strip_markdown_fences(&raw);
            serde_json::from_str::<DetectedBoxesEnvelope>(cleaned)
                .map(|env| env.receipts)
                .unwrap_or_default()
        }
        Err(err) => {
            tracing::warn!(
                filename = %filename,
                detect_model = %detect_model,
                "multi-receipt detection failed; falling back to full image: {err}"
            );
            Vec::new()
        }
    };

    if boxes.is_empty() {
        let resized = resize_max_dim(&orig, 1400);
        return vec![encode_jpeg_bytes(&resized).unwrap_or_else(|_| file_bytes.to_vec())];
    }

    tracing::info!(
        filename = %filename,
        detect_model = %detect_model,
        detected_crops = boxes.len(),
        "multi-receipt bounding boxes detected"
    );

    let mut crops = Vec::new();
    for item in boxes {
        let [bx1, by1, bx2, by2] = item.box_2d;
        // Support both pixel coordinates on the thumbnail AND 0..1000 normalized coordinates.
        let (norm_x1, norm_y1, norm_x2, norm_y2) = if bx2 <= tw + 20.0 && by2 <= th + 20.0 {
            (bx1 / tw, by1 / th, bx2 / tw, by2 / th)
        } else {
            (bx1 / 1000.0, by1 / 1000.0, bx2 / 1000.0, by2 / 1000.0)
        };
        let pad = 0.025;
        let px1 = ((norm_x1 - pad).clamp(0.0, 1.0) * w as f64).round() as u32;
        let py1 = ((norm_y1 - pad).clamp(0.0, 1.0) * h as f64).round() as u32;
        let px2 = ((norm_x2 + pad).clamp(0.0, 1.0) * w as f64).round() as u32;
        let py2 = ((norm_y2 + pad).clamp(0.0, 1.0) * h as f64).round() as u32;
        let cw = px2.saturating_sub(px1);
        let ch = py2.saturating_sub(py1);
        if cw < 80 || ch < 80 {
            continue;
        }
        let cropped = orig.crop_imm(px1, py1, cw, ch);
        let resized = resize_max_dim(&cropped, 1400);
        if let Ok(bytes) = encode_jpeg_bytes(&resized) {
            crops.push(bytes);
        }
    }

    if crops.is_empty() {
        let resized = resize_max_dim(&orig, 1400);
        vec![encode_jpeg_bytes(&resized).unwrap_or_else(|_| file_bytes.to_vec())]
    } else {
        crops
    }
}

fn deduplicate_receipts(receipts: Vec<ExtractedReceiptJson>) -> Vec<ExtractedReceiptJson> {
    let mut by_key: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut unique: Vec<ExtractedReceiptJson> = Vec::new();

    for r in receipts {
        let doc = r
            .doc_no
            .as_deref()
            .unwrap_or("")
            .trim()
            .trim_start_matches('0')
            .to_ascii_lowercase();
        let date = r
            .document_date
            .as_deref()
            .and_then(parse_turkish_or_iso_date)
            .map(|d| d.to_string())
            .unwrap_or_default();
        let total = r
            .total_payable
            .map(|d| d.round_dp(2).to_string())
            .unwrap_or_default();

        // Same doc_no + total (+ date) across overlapping crops is ALWAYS the same receipt,
        // even if a partial crop missed the top vendor header (e.g. "KAN ŞEKER" vs "ECE ECZANESİ").
        let key = if !doc.is_empty() && !total.is_empty() {
            format!("doc:{doc}|{date}|{total}")
        } else {
            let vendor = r
                .counterparty_name
                .as_deref()
                .unwrap_or("")
                .chars()
                .filter(|c| c.is_alphanumeric())
                .take(12)
                .collect::<String>()
                .to_ascii_lowercase();
            format!("vnd:{date}|{total}|{vendor}")
        };

        if let Some(&existing_idx) = by_key.get(&key) {
            // Prefer the version with a valid 10/11-digit VKN or longer vendor header name.
            let existing = &unique[existing_idx];
            let new_has_vkn = r
                .counterparty_vkn
                .as_deref()
                .map(|s| s.chars().filter(|c| c.is_ascii_digit()).count())
                .is_some_and(|n| n == 10 || n == 11);
            let old_has_vkn = existing
                .counterparty_vkn
                .as_deref()
                .map(|s| s.chars().filter(|c| c.is_ascii_digit()).count())
                .is_some_and(|n| n == 10 || n == 11);
            let new_name_len = r.counterparty_name.as_deref().unwrap_or("").len();
            let old_name_len = existing.counterparty_name.as_deref().unwrap_or("").len();
            if (new_has_vkn && !old_has_vkn) || (new_has_vkn == old_has_vkn && new_name_len > old_name_len) {
                unique[existing_idx] = r;
            }
        } else {
            by_key.insert(key, unique.len());
            unique.push(r);
        }
    }
    unique
}

/// Calls a local or LAN Ollama server (`/api/chat`) to extract 1 or more structured Turkish receipts.
///
/// When `cfg.vision_model` is a dedicated pure-OCR model (e.g. `glm-ocr`, `deepseek-ocr`),
/// runs a 2-stage pipeline (with optional `cfg.detect_model` bounding-box cropping for wide
/// multi-receipt desk photos): Stage 1 dedicated OCR (`Text Recognition:`) -> Stage 2 structured
/// JSON via `cfg.text_model` (e.g. `qwen2.5-coder:3b`), supporting multiple receipts in one photo.
pub async fn call_ollama_extract_many(
    client: &reqwest::Client,
    cfg: &OllamaOcrConfig,
    file_bytes: &[u8],
    filename: &str,
    company_nace: &str,
) -> Result<Vec<ExtractedReceiptJson>, String> {
    let endpoint = format!("{}/api/chat", cfg.base_url.trim_end_matches('/'));
    let ext = file_extension_lower(filename);
    let is_image = matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp");
    let is_dedicated_ocr = cfg.vision_model.to_ascii_lowercase().contains("ocr");

    if is_image && is_dedicated_ocr {
        let crops = prepare_receipt_crops(client, &endpoint, cfg, file_bytes, filename).await;
        let total_crops = crops.len();

        // Phase 1: Run dedicated OCR (glm-ocr) on ALL crops back-to-back so the model stays
        // hot in VRAM with zero model swapping between crops (~3s per crop).
        let mut raw_texts: Vec<(usize, String)> = Vec::with_capacity(total_crops);
        for (idx, crop_bytes) in crops.iter().enumerate() {
            let encoded_image = BASE64_STANDARD.encode(crop_bytes);
            let is_last_crop = idx + 1 == total_crops;
            let ocr_body = json!({
                "model": cfg.vision_model,
                "stream": false,
                "keep_alive": if is_last_crop { json!(0) } else { json!("10m") },
                "options": {
                    "temperature": 0,
                    "num_ctx": 4096,
                    "num_predict": 2048
                },
                "messages": [
                    { "role": "user", "content": "Text Recognition:", "images": [encoded_image] }
                ]
            });
            match send_ollama_chat(client, &endpoint, &ocr_body).await {
                Ok(txt) if !txt.trim().is_empty() => {
                    tracing::info!(
                        filename = %filename,
                        crop = idx + 1,
                        total_crops = total_crops,
                        vision_model = %cfg.vision_model,
                        chars = txt.len(),
                        "stage-1 dedicated OCR completed"
                    );
                    raw_texts.push((idx + 1, txt));
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::warn!(
                        filename = %filename,
                        crop = idx + 1,
                        "stage-1 dedicated OCR failed on crop: {err}"
                    );
                }
            }
        }

        // Phase 2: Run Turkish-fluent text model (gemma4:e4b) on ALL OCR texts back-to-back.
        // Each crop is 1 isolated receipt (with its optional POS bank slip attached below),
        // so we ask for exactly 1 receipt per crop to prevent POS slip duplication.
        let mut all_receipts = Vec::new();
        for (crop_no, raw_ocr_text) in raw_texts {
            let user_prompt = format!(
                "Dosya adı: {filename} (Fiş {crop_no}/{total_crops})\nŞirket NACE kodu: {company_nace}\n\
                 Aşağıdaki OCR metni TEK BİR FİŞE aittir (altında banka POS slibi varsa ikinci fiş yapma, aynı fişin ödeme bilgisidir). \
                 Satıcı ünvanını metnin EN ÜSTÜNDEN al ve JSON olarak çıkar:\n\n\
                 {raw_ocr_text}"
            );
            let struct_body = json!({
                "model": cfg.text_model,
                "stream": false,
                "think": false,
                "keep_alive": "30m",
                "format": "json",
                "options": {
                    "temperature": 0,
                    "num_ctx": 4096,
                    "num_predict": 2048
                },
                "messages": [
                    { "role": "system", "content": TURKISH_ACCOUNTING_SYSTEM_PROMPT },
                    { "role": "user", "content": user_prompt }
                ]
            });
            match send_ollama_chat(client, &endpoint, &struct_body).await {
                Ok(json_str) => match parse_ollama_receipts_payload(&json_str) {
                    Ok(mut parsed) => all_receipts.append(&mut parsed),
                    Err(err) => tracing::warn!(
                        filename = %filename,
                        crop = crop_no,
                        "stage-2 JSON parse failed on crop: {err}"
                    ),
                },
                Err(err) => tracing::warn!(
                    filename = %filename,
                    crop = crop_no,
                    "stage-2 structuring failed on crop: {err}"
                ),
            }
        }

        let unique = deduplicate_receipts(all_receipts);
        if unique.is_empty() {
            return Err("OCR pipeline extracted zero valid receipts from image".to_string());
        }
        return Ok(unique);
    }

    let content = if is_image {
        let encoded_image = BASE64_STANDARD.encode(file_bytes);
        let user_prompt = format!(
            "Dosya adı: {filename}\nŞirket NACE kodu: {company_nace}\n\
             Görseldeki tüm Türkçe ÖKC fişlerini veya faturaları receipts dizisine JSON olarak çıkar."
        );
        let request_body = json!({
            "model": cfg.vision_model,
            "stream": false,
            "think": false,
            "keep_alive": "30m",
            "format": "json",
            "options": {
                "temperature": 0,
                "num_ctx": 4096,
                "num_predict": 2048
            },
            "messages": [
                { "role": "system", "content": TURKISH_ACCOUNTING_SYSTEM_PROMPT },
                { "role": "user", "content": user_prompt, "images": [encoded_image] }
            ]
        });
        send_ollama_chat(client, &endpoint, &request_body).await?
    } else {
        let text_content = decode_text_fallback(file_bytes);
        let user_prompt = format!(
            "Dosya adı: {filename}\nŞirket NACE kodu: {company_nace}\n\
             Aşağıdaki Türkçe belge metnindeki tüm fiş/fatura bilgilerini receipts dizisine JSON olarak çıkar:\n\n\
             {text_content}"
        );
        let request_body = json!({
            "model": cfg.text_model,
            "stream": false,
            "think": false,
            "keep_alive": "30m",
            "format": "json",
            "options": {
                "temperature": 0,
                "num_ctx": 4096,
                "num_predict": 2048
            },
            "messages": [
                { "role": "system", "content": TURKISH_ACCOUNTING_SYSTEM_PROMPT },
                { "role": "user", "content": user_prompt }
            ]
        });
        send_ollama_chat(client, &endpoint, &request_body).await?
    };

    parse_ollama_receipts_payload(&content)
}

/// Calls Ollama to extract a single structured Turkish receipt (legacy convenience wrapper).
pub async fn call_ollama_extract(
    client: &reqwest::Client,
    cfg: &OllamaOcrConfig,
    file_bytes: &[u8],
    filename: &str,
    company_nace: &str,
) -> Result<ExtractedReceiptJson, String> {
    call_ollama_extract_many(client, cfg, file_bytes, filename, company_nace)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| "Ollama extraction returned zero receipts".to_string())
}

/// Spawns the built-in background Tokio loop that leases `ocr_extract` jobs and processes them
/// via Ollama Vision/Text, automatically bridging extracted receipts into balanced Draft vouchers.
pub fn spawn_ollama_worker(state: AppState, cfg: OllamaOcrConfig) -> tokio::task::JoinHandle<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    let poll_interval = Duration::from_millis(cfg.poll_interval_ms.max(100));

    tokio::spawn(async move {
        loop {
            let Some(job) = state.lease_next_job("ollama-local", 900) else {
                tokio::time::sleep(poll_interval).await;
                continue;
            };

            let storage_key = match state.resolve_leased_blob_key(job.job_id, &job.lease_token) {
                Ok(key) => key,
                Err(err) => {
                    tracing::warn!(
                        job_id = %job.job_id,
                        "ollama worker failed to resolve blob key: {err}"
                    );
                    tokio::time::sleep(poll_interval).await;
                    continue;
                }
            };

            let file_bytes = match state.storage.get_object(&storage_key) {
                Ok(bytes) => bytes,
                Err(err) => {
                    tracing::warn!(
                        job_id = %job.job_id,
                        storage_key = %storage_key,
                        "ollama worker failed to read blob from storage: {err}"
                    );
                    tokio::time::sleep(poll_interval).await;
                    continue;
                }
            };

            let filename = job
                .payload
                .get("filename")
                .and_then(|v| v.as_str())
                .unwrap_or("receipt.jpg");

            match call_ollama_extract_many(&client, &cfg, &file_bytes, filename, &job.company_nace)
                .await
            {
                Ok(receipts) => {
                    let receipt_count = receipts.len();
                    let total_lines: usize = receipts.iter().map(|r| r.lines.len()).sum();
                    let envelope = ExtractedReceiptsEnvelope { receipts };
                    match serde_json::to_value(&envelope) {
                        Ok(result_value) => {
                            let confidence = Decimal::new(90, 2);
                            if let Err(err) = state.complete_job_and_generate_voucher(
                                job.job_id,
                                &job.lease_token,
                                confidence,
                                result_value,
                            ) {
                                tracing::warn!(
                                    job_id = %job.job_id,
                                    "ollama worker failed to complete job and generate voucher: {err}"
                                );
                            } else {
                                tracing::info!(
                                    job_id = %job.job_id,
                                    filename = %filename,
                                    receipts = receipt_count,
                                    lines = total_lines,
                                    "ollama worker completed OCR extraction and generated draft voucher(s)"
                                );
                            }
                        }
                        Err(err) => {
                            tracing::warn!(
                                job_id = %job.job_id,
                                "ollama worker failed to serialize extracted receipts: {err}"
                            );
                        }
                    }
                }
                Err(err) => {
                    tracing::warn!(
                        job_id = %job.job_id,
                        filename = %filename,
                        "ollama OCR extraction failed: {err}"
                    );
                    tokio::time::sleep(poll_interval).await;
                }
            }
        }
    })
}
