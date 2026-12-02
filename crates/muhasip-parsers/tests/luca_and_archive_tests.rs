use std::io::{Cursor, Write};

use encoding_rs::WINDOWS_1254;
use muhasip_domain::account::AccountSource;
use muhasip_parsers::{
    decode_turkish_text, parse_luca_account_plan_csv, unpack_zip_safely, ParserError, ZipLimits,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn build_zip(entries: &[(&str, &[u8], CompressionMethod)]) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut buf);
        for (name, data, method) in entries {
            let options = SimpleFileOptions::default().compression_method(*method);
            writer.start_file(*name, options).expect("start zip entry");
            writer.write_all(data).expect("write zip entry");
        }
        writer.finish().expect("finish zip");
    }
    buf.into_inner()
}

#[test]
fn decodes_cp1254_turkish_luca_csv_cleanly() {
    let csv_text = "100;KASA;\r\n102.01.01;AAAAA Bankası Üsküdar Şb.TL;\r\n";
    let (encoded, _, had_unmappable) = WINDOWS_1254.encode(csv_text);
    assert!(!had_unmappable);

    let accounts = parse_luca_account_plan_csv(&encoded).expect("should parse CP1254 CSV");
    assert_eq!(accounts.len(), 2);

    assert_eq!(accounts[0].root_code, "100");
    assert_eq!(accounts[0].account_code, "100");
    assert_eq!(accounts[0].name, "KASA");
    assert_eq!(accounts[0].source, AccountSource::LucaImport);
    assert_eq!(accounts[0].counterparty_vkn, None);

    assert_eq!(accounts[1].root_code, "102");
    assert_eq!(accounts[1].account_code, "102.01.01");
    assert_eq!(accounts[1].name, "AAAAA Bankası Üsküdar Şb.TL");
    assert!(!accounts[1].name.contains('\u{FFFD}'));
    assert_eq!(accounts[1].source, AccountSource::LucaImport);
    assert_eq!(accounts[1].counterparty_vkn, None);
}

#[test]
fn decodes_utf8_with_bom_and_skips_empty_lines_and_header() {
    let csv_utf8_bom = "\u{FEFF}KOD;AD;\n\n  120.01.001 ; ABC A.Ş. ; \r\n\n";
    let accounts =
        parse_luca_account_plan_csv(csv_utf8_bom.as_bytes()).expect("should parse UTF-8 BOM CSV");
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].root_code, "120");
    assert_eq!(accounts[0].account_code, "120.01.001");
    assert_eq!(accounts[0].name, "ABC A.Ş.");
    assert_eq!(accounts[0].source, AccountSource::LucaImport);
    assert_eq!(accounts[0].counterparty_vkn, None);
}

#[test]
fn decode_turkish_text_handles_utf8_and_cp1254() {
    let sample = "ĞÜŞİÖÇ ğüşiöç Bankası";
    assert_eq!(decode_turkish_text(sample.as_bytes()), sample);

    let (cp1254_bytes, _, _) = WINDOWS_1254.encode(sample);
    let decoded = decode_turkish_text(&cp1254_bytes);
    assert_eq!(decoded, sample);
    assert!(!decoded.contains('\u{FFFD}'));
}

#[test]
fn parse_luca_csv_rejects_malformed_lines() {
    let bad = b"100_NO_SEMICOLON\n";
    let err = parse_luca_account_plan_csv(bad).expect_err("missing delimiter should fail");
    assert!(matches!(err, ParserError::InvalidCsv(_)));
}

#[test]
fn unpack_zip_rejects_path_traversal() {
    let bytes = build_zip(&[("../evil.xml", b"<xml/>", CompressionMethod::Stored)]);
    let err = unpack_zip_safely(&bytes, ZipLimits::default())
        .expect_err("path traversal should be rejected");
    assert!(matches!(err, ParserError::UnsafeArchivePath(_)));

    for bad_path in ["/etc/passwd", r"C:\evil.xml", r"sub\..\evil.xml", "a\\b.xml"] {
        let z = build_zip(&[(bad_path, b"data", CompressionMethod::Stored)]);
        let e = unpack_zip_safely(&z, ZipLimits::default())
            .expect_err("unsafe path should be rejected");
        assert!(
            matches!(e, ParserError::UnsafeArchivePath(_)),
            "expected UnsafeArchivePath for {bad_path}, got {e:?}"
        );
    }
}

#[test]
fn unpack_zip_rejects_exceeding_total_bytes_and_file_count() {
    let payload = vec![b'A'; 128];
    let big_zip = build_zip(&[("invoices/big.xml", &payload, CompressionMethod::Stored)]);
    let err_bytes = unpack_zip_safely(
        &big_zip,
        ZipLimits {
            max_files: 10,
            max_total_bytes: 64,
            max_compression_ratio: 100,
        },
    )
    .expect_err("exceeding max_total_bytes should fail");
    assert!(matches!(err_bytes, ParserError::ArchiveLimitExceeded(_)));

    let two_files_zip = build_zip(&[
        ("a.xml", b"<a/>", CompressionMethod::Stored),
        ("b.xml", b"<b/>", CompressionMethod::Stored),
    ]);
    let err_files = unpack_zip_safely(
        &two_files_zip,
        ZipLimits {
            max_files: 1,
            max_total_bytes: 1024,
            max_compression_ratio: 100,
        },
    )
    .expect_err("exceeding max_files should fail");
    assert!(matches!(err_files, ParserError::ArchiveLimitExceeded(_)));
}

#[test]
fn unpack_zip_rejects_excessive_compression_ratio() {
    let payload = vec![b'0'; 20_000];
    let bomb_zip = build_zip(&[("bomb.xml", &payload, CompressionMethod::Deflated)]);
    let err = unpack_zip_safely(
        &bomb_zip,
        ZipLimits {
            max_files: 10,
            max_total_bytes: 10_000_000,
            max_compression_ratio: 10,
        },
    )
    .expect_err("high compression ratio should fail");
    assert!(matches!(err, ParserError::ArchiveLimitExceeded(_)));
}

#[test]
fn unpack_zip_extracts_valid_files() {
    let xml = b"<Invoice><ID>F1</ID></Invoice>";
    let bytes = build_zip(&[("invoices/f1.xml", xml, CompressionMethod::Deflated)]);
    let files = unpack_zip_safely(&bytes, ZipLimits::default()).expect("valid zip should extract");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "invoices/f1.xml");
    assert_eq!(files[0].bytes, xml);
}
