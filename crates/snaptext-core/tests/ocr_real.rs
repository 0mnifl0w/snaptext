//! Required by CI with SNAPTEXT_REQUIRE_OCR=1. Local opt-in: cargo test -- --ignored.
use snaptext_core::ocr::Ocr;
use std::{path::PathBuf, time::Duration};

#[test]
#[ignore = "requires installed Tesseract and rus/eng models; CI runs explicitly"]
fn recognizes_real_russian_and_english_fixture() {
    let engine = Ocr::new(
        std::env::var_os("SNAPTEXT_TESSERACT")
            .unwrap_or_else(|| "tesseract".into())
            .into(),
        std::env::var_os("SNAPTEXT_TESSDATA").map(PathBuf::from),
        Duration::from_secs(30),
    );
    let image = image::open(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/bilingual.png"
    ))
    .unwrap();
    let result = engine
        .recognize(&image)
        .expect("install Tesseract and both models before running this test");
    let normalized = result.to_lowercase();
    assert!(
        normalized.contains("привет"),
        "Russian text missing: {result}"
    );
    assert!(
        normalized.contains("hello"),
        "English text missing: {result}"
    );
    assert!(normalized.contains("2026"), "Digits missing: {result}");
}

#[test]
#[ignore = "requires installed Tesseract; CI runs explicitly"]
fn recognition_timeout_terminates_process() {
    let engine = Ocr::new(
        std::env::var_os("SNAPTEXT_TESSERACT")
            .unwrap_or_else(|| "tesseract".into())
            .into(),
        std::env::var_os("SNAPTEXT_TESSDATA").map(PathBuf::from),
        Duration::ZERO,
    );
    let image = image::open(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/bilingual.png"
    ))
    .unwrap();
    assert!(engine
        .recognize(&image)
        .unwrap_err()
        .to_string()
        .contains("timed out"));
}
