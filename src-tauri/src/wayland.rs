use anyhow::Result;
use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use futures_util::StreamExt;
use tauri::{Emitter, Manager};

pub async fn shortcuts(app: tauri::AppHandle) -> Result<()> {
    let portal = GlobalShortcuts::new().await?;
    let session = portal.create_session().await?;
    let session_path = serde_json::to_value(&session)?;
    let shortcuts = [
        NewShortcut::new("capture", "SnapText: новый снимок").preferred_trigger("CTRL+SHIFT+s"),
        NewShortcut::new("ocr", "SnapText: снимок с OCR").preferred_trigger("CTRL+SHIFT+t"),
    ];
    let mut events = portal.receive_activated().await?;
    portal
        .bind_shortcuts(&session, &shortcuts, None)
        .await?
        .response()?;
    while let Some(event) = events.next().await {
        if Some(event.session_handle().as_str()) != session_path.as_str()
            || !["capture", "ocr"].contains(&event.shortcut_id())
        {
            continue;
        }
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
        }
        app.emit("capture-request", event.shortcut_id() == "ocr")?;
    }
    Ok(())
}
