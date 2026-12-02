use crate::ParserError;

/// Structured fields deterministically extracted from Turkish GİB Vergi Levhası text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxCertificateData {
    pub vkn_or_tckn: String,
    pub title: String,
    pub tax_office: String,
    pub primary_nace_code: String,
    pub tax_year: Option<u16>,
}

/// Folds Turkish letters to ASCII uppercase and collapses punctuation/whitespace
/// so label matching is case- and locale-insensitive.
fn normalize_label(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;

    for ch in input.chars() {
        let mapped = match ch {
            'İ' | 'I' | 'ı' | 'i' => Some('I'),
            'Ğ' | 'ğ' => Some('G'),
            'Ü' | 'ü' => Some('U'),
            'Ş' | 'ş' => Some('S'),
            'Ö' | 'ö' => Some('O'),
            'Ç' | 'ç' => Some('C'),
            '.' => continue, // e.g. "T.C." -> "TC"
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_uppercase()),
            _ => None,
        };

        match mapped {
            Some(c) => {
                out.push(c);
                prev_space = false;
            }
            None => {
                if !prev_space {
                    out.push(' ');
                    prev_space = true;
                }
            }
        }
    }

    out.trim().to_string()
}

fn is_known_label(norm: &str) -> bool {
    matches!(
        norm,
        "VERGI KIMLIK NO"
            | "VERGI KIMLIK NUMARASI"
            | "VKN"
            | "TC KIMLIK NO"
            | "TC KIMLIK NUMARASI"
            | "TCKN"
            | "TICARET UNVANI"
            | "UNVANI"
            | "ADI SOYADI"
            | "AD SOYAD"
            | "VERGI DAIRESI"
            | "VERGI DAIRESI MUDURLUGU"
            | "TAKVIM YILI"
            | "VERGILENDIRME DONEMI"
            | "ISE BASLAMA TARIHI"
            | "ANA FAALIYET KODU VE ADI"
            | "MATRAH"
    )
}

fn extract_digits_token(s: &str, min_len: usize, max_len: usize) -> Option<String> {
    let mut current = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            current.push(ch);
        } else {
            if current.len() >= min_len && current.len() <= max_len {
                return Some(current);
            }
            current.clear();
        }
    }
    if current.len() >= min_len && current.len() <= max_len {
        return Some(current);
    }
    None
}

/// Scans `text` for the first 6-digit NACE code matching `DD.DD.DD` bounded by non-digits.
fn extract_nace_code(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    if bytes.len() < 8 {
        return None;
    }

    for i in 0..=bytes.len() - 8 {
        let slice = &bytes[i..i + 8];
        let matches_pattern = slice[0].is_ascii_digit()
            && slice[1].is_ascii_digit()
            && slice[2] == b'.'
            && slice[3].is_ascii_digit()
            && slice[4].is_ascii_digit()
            && slice[5] == b'.'
            && slice[6].is_ascii_digit()
            && slice[7].is_ascii_digit();

        if !matches_pattern {
            continue;
        }

        let prev_is_digit = i > 0 && bytes[i - 1].is_ascii_digit();
        let next_is_digit = i + 8 < bytes.len() && bytes[i + 8].is_ascii_digit();
        if !prev_is_digit && !next_is_digit {
            return std::str::from_utf8(slice).ok().map(ToOwned::to_owned);
        }
    }

    None
}

fn split_label_and_value<'a>(line: &'a str) -> (String, &'a str) {
    if let Some((left, right)) = line.split_once(':') {
        return (normalize_label(left), right.trim());
    }

    // Support space-separated "LABEL VALUE" without a colon for common labels.
    let prefixes = [
        ("VERGI KIMLIK NUMARASI", 3),
        ("VERGI KIMLIK NO", 3),
        ("TC KIMLIK NUMARASI", 3),
        ("TC KIMLIK NO", 3),
        ("VERGI DAIRESI MUDURLUGU", 3),
        ("VERGI DAIRESI", 2),
        ("TICARET UNVANI", 2),
        ("ADI SOYADI", 2),
        ("TAKVIM YILI", 2),
    ];

    let words: Vec<&str> = line.split_whitespace().collect();
    for (target, word_count) in prefixes {
        if words.len() >= word_count {
            let candidate = normalize_label(&words[..word_count].join(" "));
            if candidate == target {
                // Find byte offset after the `word_count`-th word in `line`.
                let mut rest = line;
                for w in &words[..word_count] {
                    if let Some(pos) = rest.find(w) {
                        rest = &rest[pos + w.len()..];
                    }
                }
                return (candidate, rest.trim());
            }
        }
    }

    (normalize_label(line), "")
}

/// Deterministically extracts taxpayer metadata and 6-digit NACE code from Turkish Vergi Levhası text.
pub fn parse_vergi_levhasi_text(text: &str) -> Result<TaxCertificateData, ParserError> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();

    let mut vkn_or_tckn: Option<String> = None;
    let mut title: Option<String> = None;
    let mut tax_office: Option<String> = None;
    let mut tax_year: Option<u16> = None;

    for (idx, line) in lines.iter().enumerate() {
        let (label, raw_value) = split_label_and_value(line);
        let value = if !raw_value.is_empty() {
            raw_value
        } else if let Some(next_line) = lines.get(idx + 1) {
            let (next_label, _) = split_label_and_value(next_line);
            if !is_known_label(&next_label) {
                next_line
            } else {
                ""
            }
        } else {
            ""
        };

        if value.is_empty() {
            continue;
        }

        match label.as_str() {
            "VERGI KIMLIK NO" | "VERGI KIMLIK NUMARASI" | "VKN" | "TC KIMLIK NO"
            | "TC KIMLIK NUMARASI" | "TCKN" => {
                if vkn_or_tckn.is_none() {
                    if let Some(digits) = extract_digits_token(value, 10, 11) {
                        vkn_or_tckn = Some(digits);
                    }
                }
            }
            "TICARET UNVANI" | "UNVANI" => {
                title = Some(value.to_string());
            }
            "ADI SOYADI" | "AD SOYAD" => {
                if title.is_none() {
                    title = Some(value.to_string());
                }
            }
            "VERGI DAIRESI" | "VERGI DAIRESI MUDURLUGU" => {
                if tax_office.is_none() {
                    tax_office = Some(value.to_string());
                }
            }
            "TAKVIM YILI" | "VERGILENDIRME DONEMI" => {
                if tax_year.is_none() {
                    if let Some(digits) = extract_digits_token(value, 4, 4) {
                        if let Ok(year) = digits.parse::<u16>() {
                            if (1900..=2100).contains(&year) {
                                tax_year = Some(year);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    let vkn_or_tckn =
        vkn_or_tckn.ok_or_else(|| ParserError::MissingField("vkn_or_tckn".to_string()))?;
    let title = title.ok_or_else(|| ParserError::MissingField("title".to_string()))?;
    let tax_office =
        tax_office.ok_or_else(|| ParserError::MissingField("tax_office".to_string()))?;
    let primary_nace_code = extract_nace_code(text)
        .ok_or_else(|| ParserError::MissingField("primary_nace_code".to_string()))?;

    Ok(TaxCertificateData {
        vkn_or_tckn,
        title,
        tax_office,
        primary_nace_code,
        tax_year,
    })
}
