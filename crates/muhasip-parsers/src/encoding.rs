use encoding_rs::{Encoding, WINDOWS_1254};

/// Decodes raw text bytes, auto-detecting BOM, valid UTF-8, and Turkish Windows-1254 (CP1254).
pub fn decode_turkish_text(bytes: &[u8]) -> String {
    if let Some((encoding, _)) = Encoding::for_bom(bytes) {
        let (decoded, _) = encoding.decode_with_bom_removal(bytes);
        return decoded.into_owned();
    }

    if let Ok(utf8) = std::str::from_utf8(bytes) {
        return utf8.to_owned();
    }

    let (decoded, _, _) = WINDOWS_1254.decode(bytes);
    decoded.into_owned()
}
