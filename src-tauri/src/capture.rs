use anyhow::{Context, Result};
use image::DynamicImage;
use serde::Serialize;

#[derive(Serialize)]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
}

pub fn monitors() -> Result<Vec<MonitorInfo>> {
    Ok(xcap::Monitor::all()?
        .iter()
        .enumerate()
        .map(|(index, monitor)| MonitorInfo {
            index,
            name: monitor
                .name()
                .unwrap_or_else(|_| format!("Monitor {}", index + 1)),
        })
        .collect())
}

pub async fn capture(index: usize) -> Result<DynamicImage> {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        let response = ashpd::desktop::screenshot::Screenshot::request()
            .interactive(true)
            .modal(true)
            .send()
            .await?
            .response()?;
        let url = url::Url::parse(response.uri().as_str())?;
        let path = url
            .to_file_path()
            .map_err(|_| anyhow::anyhow!("Portal returned a non-local image"))?;
        return Ok(image::open(path)?);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let monitors = xcap::Monitor::all()?;
        let monitor = monitors
            .get(index)
            .context("Selected monitor no longer exists")?;
        let pixels = monitor.capture_image()?;
        Ok(DynamicImage::ImageRgba8(
            image::RgbaImage::from_raw(pixels.width(), pixels.height(), pixels.into_raw())
                .context("Invalid captured pixels")?,
        ))
    })
    .await?
}
