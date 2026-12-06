#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod capture;
mod commands;
#[cfg(target_os = "linux")]
mod wayland;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

fn reveal(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            reveal(app);
            if args.iter().any(|a| a == "--capture" || a == "--ocr") {
                let _ = app.emit("capture-request", args.iter().any(|a| a == "--ocr"));
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            app.manage(commands::setup(app)?);
            let state = app.state::<commands::AppState>();
            if std::env::var_os("WAYLAND_DISPLAY").is_some() {
                #[cfg(target_os = "linux")]
                {
                    let handle = app.handle().clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(error) = wayland::shortcuts(handle.clone()).await {
                            let state = handle.state::<commands::AppState>();
                            if let Ok(mut warnings) = state.warnings.lock() {
                                warnings.push(format!("Wayland GlobalShortcuts недоступен ({error}). Назначьте в настройках окружения команды snaptext --capture и snaptext --ocr."));
                            };
                        }
                    });
                }
            } else {
                for (shortcut, ocr) in [("Ctrl+Shift+S", false), ("Ctrl+Shift+T", true)] {
                    if let Err(error) = app.global_shortcut().on_shortcut(shortcut, move |app, _, event| {
                        if event.state() == ShortcutState::Pressed { reveal(app); let _ = app.emit("capture-request", ocr); }
                    }) { state.warnings.lock().unwrap().push(format!("Не удалось назначить {shortcut}: {error}")); }
                }
            }
            let tray_result = (|| -> tauri::Result<()> {
                let capture = tauri::menu::MenuItem::with_id(app, "capture", "Новый снимок", true, None::<&str>)?;
                let show = tauri::menu::MenuItem::with_id(app, "show", "Открыть SnapText", true, None::<&str>)?;
                let quit = tauri::menu::MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
                let menu = tauri::menu::Menu::with_items(app, &[&capture, &show, &quit])?;
                let pixels: Vec<u8> = (0..32*32).flat_map(|_| [56,189,248,255]).collect();
                tauri::tray::TrayIconBuilder::new().icon(tauri::image::Image::new_owned(pixels,32,32))
                    .tooltip("SnapText").menu(&menu).on_menu_event(|app,event| match event.id.as_ref() {
                        "quit" => app.exit(0),
                        "capture" => { reveal(app); let _ = app.emit("capture-request", false); },
                        _ => reveal(app),
                    }).build(app)?;
                Ok(())
            })();
            if let Err(error) = tray_result { state.warnings.lock().unwrap().push(format!("Трей недоступен: {error}")); }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![commands::capture,commands::monitors,commands::recognize,commands::save_capture,commands::search_history,commands::load_history,commands::delete_history,commands::status,commands::initial_capture,commands::export_png,commands::selection_mode])
        .run(tauri::generate_context!()).expect("SnapText startup failed");
}
