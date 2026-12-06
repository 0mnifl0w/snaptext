use image::{DynamicImage, Rgba, RgbaImage};
use snaptext_core::{
    history::History,
    image_ops::{blur, crop, prepare, Rect},
    ocr::Ocr,
};
use std::time::Duration;

fn sample() -> DynamicImage {
    DynamicImage::ImageRgba8(RgbaImage::from_fn(12, 8, |x, _| {
        if x < 6 {
            Rgba([0, 0, 0, 255])
        } else {
            Rgba([255, 255, 255, 255])
        }
    }))
}

#[test]
fn crop_preserves_selected_pixels_and_rejects_outside_bounds() {
    let result = crop(
        &sample(),
        Rect {
            x: 6,
            y: 2,
            width: 3,
            height: 4,
        },
    )
    .unwrap();
    assert_eq!((result.width(), result.height()), (3, 4));
    assert_eq!(result.to_rgba8().get_pixel(0, 0).0, [255, 255, 255, 255]);
    for rect in [
        Rect {
            x: 0,
            y: 0,
            width: 0,
            height: 1,
        },
        Rect {
            x: 11,
            y: 0,
            width: 2,
            height: 1,
        },
        Rect {
            x: u32::MAX,
            y: 0,
            width: 2,
            height: 1,
        },
    ] {
        assert!(crop(&sample(), rect).is_err());
    }
}

#[test]
fn blur_changes_only_pixels_inside_requested_region() {
    let original = sample();
    let output = blur(
        &original,
        Rect {
            x: 3,
            y: 1,
            width: 6,
            height: 6,
        },
        3.0,
    )
    .unwrap()
    .to_rgba8();
    assert_eq!(output.get_pixel(0, 0), original.to_rgba8().get_pixel(0, 0));
    assert!(output.get_pixel(5, 3).0[0] > 0);
    assert!(blur(
        &original,
        Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1
        },
        f32::NAN
    )
    .is_err());
}

#[test]
fn preparation_enlarges_small_text_without_changing_aspect_ratio() {
    let output = prepare(&sample()).unwrap();
    assert_eq!((output.width(), output.height()), (36, 24));
    assert_eq!(output.color(), image::ColorType::L8);
}

#[test]
fn history_reopens_searches_cyrillic_and_deletes_image() {
    let dir = tempfile::tempdir().unwrap();
    let mut history = History::open(dir.path()).unwrap();
    let entry = history.save(&sample(), "Привет мир\nHello world").unwrap();
    assert_eq!(history.search("привет", 20).unwrap()[0].id, entry.id);
    assert_eq!(history.search("hello", 20).unwrap().len(), 1);
    assert!(history.search("\" OR * --", 20).unwrap().is_empty());
    drop(history);
    let mut reopened = History::open(dir.path()).unwrap();
    assert_eq!(reopened.search("", 20).unwrap().len(), 1);
    assert!(reopened.load(&entry.id).is_ok());
    assert!(reopened.load("../../secret").is_err());
    reopened.delete(&entry.id).unwrap();
    assert!(reopened.search("", 20).unwrap().is_empty());
    assert!(!dir
        .path()
        .join("images")
        .join(format!("{}.png", entry.id))
        .exists());
}

#[test]
fn ocr_missing_executable_returns_actionable_error() {
    let engine = Ocr::new(
        "missing-snaptext-engine".into(),
        None,
        Duration::from_secs(1),
    );
    let error = engine.recognize(&sample()).unwrap_err().to_string();
    assert!(error.contains("Tesseract"), "{error}");
}

#[test]
fn ocr_failed_process_returns_failure_instead_of_empty_text() {
    // The real test executable rejects Tesseract's positional arguments.
    let engine = Ocr::new(
        std::env::current_exe().unwrap(),
        None,
        Duration::from_secs(5),
    );
    let error = engine.recognize(&sample()).unwrap_err().to_string();
    assert!(error.contains("Tesseract failed"), "{error}");
}
