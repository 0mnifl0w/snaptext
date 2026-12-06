use anyhow::{ensure, Result};
use image::{imageops::FilterType, DynamicImage, GenericImage};
use serde::{Deserialize, Serialize};

pub const MAX_PIXELS: u64 = 60_000_000;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub fn validate(image: &DynamicImage) -> Result<()> {
    ensure!(image.width() > 0 && image.height() > 0, "Empty image");
    ensure!(
        u64::from(image.width()) * u64::from(image.height()) <= MAX_PIXELS,
        "Image exceeds 60 megapixels"
    );
    Ok(())
}

fn validate_rect(image: &DynamicImage, rect: Rect) -> Result<()> {
    validate(image)?;
    ensure!(rect.width > 0 && rect.height > 0, "Selection is empty");
    ensure!(
        rect.x
            .checked_add(rect.width)
            .is_some_and(|v| v <= image.width())
            && rect
                .y
                .checked_add(rect.height)
                .is_some_and(|v| v <= image.height()),
        "Selection outside image"
    );
    Ok(())
}

pub fn crop(image: &DynamicImage, rect: Rect) -> Result<DynamicImage> {
    validate_rect(image, rect)?;
    Ok(image.crop_imm(rect.x, rect.y, rect.width, rect.height))
}

pub fn blur(image: &DynamicImage, rect: Rect, sigma: f32) -> Result<DynamicImage> {
    ensure!(
        sigma.is_finite() && sigma > 0.0 && sigma <= 100.0,
        "Invalid blur radius"
    );
    let region = crop(image, rect)?.blur(sigma);
    let mut output = image.clone();
    output.copy_from(&region, rect.x, rect.y)?;
    Ok(output)
}

pub fn prepare(image: &DynamicImage) -> Result<DynamicImage> {
    validate(image)?;
    let factor = if image.height() < 1000 { 3 } else { 1 };
    let factor =
        if u64::from(image.width()) * u64::from(image.height()) * factor * factor <= MAX_PIXELS {
            factor as u32
        } else {
            1
        };
    Ok(DynamicImage::ImageLuma8(
        image
            .resize_exact(
                image.width() * factor,
                image.height() * factor,
                FilterType::Lanczos3,
            )
            .to_luma8(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_image_cannot_reach_ocr_or_history() {
        let empty = DynamicImage::new_rgba8(0, 2);
        assert!(validate(&empty).is_err());
        assert!(prepare(&empty).is_err());
    }
}
