use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{DynamicImage, ImageReader, Limits};
use serde::Serialize;
use snaptext_core::{
    history::{Entry, History},
    ocr::Ocr,
};
use std::{io::Cursor, path::PathBuf, sync::Mutex, time::Duration};
use tauri::{Manager, State};

pub struct AppState {
    pub root: PathBuf,
    pub executable: PathBuf,
    pub tessdata: Option<PathBuf>,
    pub warnings: Mutex<Vec<String>>,
    pub initial_capture: Mutex<Option<bool>>,
    pub selection_window:
        Mutex<Option<(tauri::PhysicalPosition<i32>, tauri::PhysicalSize<u32>, bool)>>,
}

#[derive(Serialize)]
pub struct Status {
    pub engine: String,
    pub models: Option<String>,
    pub warnings: Vec<String>,
    pub data_directory: String,
}

fn decode(encoded: &str) -> Result<DynamicImage> {
    ensure!(encoded.len() <= 90_000_000, "Image payload too large");
    let bytes = STANDARD.decode(
        encoded
            .strip_prefix("data:image/png;base64,")
            .unwrap_or(encoded),
    )?;
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(20000);
    limits.max_image_height = Some(20000);
    limits.max_alloc = Some(256_000_000);
    reader.limits(limits);
    let image = reader.decode()?;
    snaptext_core::image_ops::validate(&image)?;
    Ok(image)
}

fn encode(image: &DynamicImage) -> Result<String> {
    snaptext_core::image_ops::validate(image)?;
    let mut buffer = Cursor::new(Vec::new());
    image.write_to(&mut buffer, image::ImageFormat::Png)?;
    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(buffer.into_inner())
    ))
}

async fn blocking<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn capture(app: tauri::AppHandle, index: usize) -> Result<String, String> {
    let window = app
        .get_webview_window("main")
        .ok_or("Main window missing")?;
    window.hide().map_err(|e| e.to_string())?;
    // Let the compositor remove the window before screen capture.
    blocking(|| {
        std::thread::sleep(Duration::from_millis(250));
        Ok(())
    })
    .await?;
    let result = super::capture::capture(index).await;
    let _ = window.show();
    let _ = window.set_focus();
    let image = result.map_err(|e| format!("Capture failed: {e:#}"))?;
    blocking(move || encode(&image)).await
}

#[tauri::command]
pub async fn monitors() -> Result<Vec<super::capture::MonitorInfo>, String> {
    blocking(super::capture::monitors).await
}

#[tauri::command]
pub async fn recognize(state: State<'_, AppState>, png: String) -> Result<String, String> {
    let engine = Ocr::new(
        state.executable.clone(),
        state.tessdata.clone(),
        Duration::from_secs(45),
    );
    blocking(move || engine.recognize(&decode(&png)?)).await
}

#[tauri::command]
pub async fn export_png(png: String) -> Result<bool, String> {
    let image = blocking(move || decode(&png)).await?;
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_title("Сохранить снимок SnapText")
        .add_filter("PNG", &["png"])
        .set_file_name("snaptext.png")
        .save_file()
        .await
    else {
        return Ok(false);
    };
    let path = file.path().to_owned();
    blocking(move || {
        image.save_with_format(path, image::ImageFormat::Png)?;
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn save_capture(
    state: State<'_, AppState>,
    png: String,
    text: String,
) -> Result<Entry, String> {
    let root = state.root.clone();
    blocking(move || History::open(&root)?.save(&decode(&png)?, &text)).await
}

#[tauri::command]
pub async fn search_history(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<Entry>, String> {
    let root = state.root.clone();
    blocking(move || History::open(&root)?.search(&query, 100)).await
}

#[tauri::command]
pub async fn load_history(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let root = state.root.clone();
    blocking(move || encode(&History::open(&root)?.load(&id)?)).await
}

#[tauri::command]
pub async fn delete_history(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let root = state.root.clone();
    blocking(move || History::open(&root)?.delete(&id)).await
}

#[tauri::command]
pub fn status(state: State<'_, AppState>) -> Result<Status, String> {
    Ok(Status {
        engine: state.executable.display().to_string(),
        models: state.tessdata.as_ref().map(|v| v.display().to_string()),
        warnings: state.warnings.lock().map_err(|e| e.to_string())?.clone(),
        data_directory: state.root.display().to_string(),
    })
}

#[tauri::command]
pub fn initial_capture(state: State<'_, AppState>) -> Result<Option<bool>, String> {
    Ok(state
        .initial_capture
        .lock()
        .map_err(|error| error.to_string())?
        .take())
}

#[tauri::command]
pub fn selection_mode(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    active: bool,
    index: usize,
) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("Main window missing")?;
    let mut previous = state
        .selection_window
        .lock()
        .map_err(|error| error.to_string())?;
    if active {
        if previous.is_some() {
            return Ok(());
        }
        let position = window.outer_position().map_err(|e| e.to_string())?;
        let size = window.inner_size().map_err(|e| e.to_string())?;
        let maximized = window.is_maximized().map_err(|e| e.to_string())?;
        *previous = Some((position, size, maximized));
        #[cfg(not(target_os = "linux"))]
        if let Ok(monitors) = xcap::Monitor::all() {
            if let Some(monitor) = monitors.get(index) {
                if let (Ok(x), Ok(y)) = (monitor.x(), monitor.y()) {
                    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
                }
            }
        }
        #[cfg(target_os = "linux")]
        let _ = index;
        if let Err(error) = window.set_fullscreen(true) {
            *previous = None;
            return Err(error.to_string());
        }
    } else if let Some((position, size, maximized)) = previous.take() {
        window.set_fullscreen(false).map_err(|e| e.to_string())?;
        window.set_position(position).map_err(|e| e.to_string())?;
        window.set_size(size).map_err(|e| e.to_string())?;
        if maximized {
            window.maximize().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn setup(app: &tauri::App) -> Result<AppState> {
    let root = app.path().app_data_dir()?;
    History::open(&root)?;
    let resources = app.path().resource_dir()?.join("ocr");
    let bundled = resources.join(if cfg!(windows) {
        "tesseract.exe"
    } else {
        "bin/tesseract"
    });
    let executable = std::env::var_os("SNAPTEXT_TESSERACT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if bundled.is_file() {
                bundled
            } else {
                PathBuf::from("tesseract")
            }
        });
    let models = resources.join("tessdata");
    let tessdata = std::env::var_os("SNAPTEXT_TESSDATA")
        .map(PathBuf::from)
        .or_else(|| models.is_dir().then_some(models));
    let mut warnings = Vec::new();
    if let Some(path) = &tessdata {
        for language in ["rus", "eng"] {
            if !path.join(format!("{language}.traineddata")).is_file() {
                warnings.push(format!("Отсутствует модель OCR: {language}"));
            }
        }
    }
    std::fs::create_dir_all(&root).context("Cannot create app data directory")?;
    let args: Vec<String> = std::env::args().collect();
    let initial = args
        .iter()
        .any(|arg| arg == "--capture" || arg == "--ocr")
        .then(|| args.iter().any(|arg| arg == "--ocr"));
    Ok(AppState {
        root,
        executable,
        tessdata,
        warnings: Mutex::new(warnings),
        initial_capture: Mutex::new(initial),
        selection_window: Mutex::new(None),
    })
}
