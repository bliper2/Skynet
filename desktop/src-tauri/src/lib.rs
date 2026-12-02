#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = app
                .config()
                .app
                .windows
                .first()
                .ok_or("Skynet needs a main window")?;

            tauri::WebviewWindowBuilder::from_config(app, window)?
                .on_permission_request(|_, kind| match kind {
                    tauri::webview::PermissionKind::Camera
                    | tauri::webview::PermissionKind::Microphone
                    | tauri::webview::PermissionKind::DisplayCapture => {
                        tauri::webview::PermissionResponse::Default
                    }
                    _ => tauri::webview::PermissionResponse::Deny,
                })
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start Skynet");
}
