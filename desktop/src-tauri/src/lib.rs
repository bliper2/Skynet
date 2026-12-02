use tauri_plugin_opener::OpenerExt;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> Result<(), tauri::Error> {
    let builder = tauri::Builder::default().plugin(tauri_plugin_opener::init());
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());

    builder
        .setup(|app| {
            let window = app.config().app.windows.first().ok_or("Skynet needs a main window")?;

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
        .invoke_handler(tauri::generate_handler![
            client_info,
            check_for_update,
            install_update,
            open_android_update,
            open_portable_download
        ])
        .run(tauri::generate_context!())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ClientInfo {
    version: String,
    portable: bool,
    platform: &'static str,
}

#[tauri::command]
fn client_info() -> ClientInfo {
    ClientInfo {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        portable: is_portable(),
        platform: if cfg!(target_os = "android") {
            "android"
        } else if cfg!(target_os = "windows") {
            "windows"
        } else {
            "other"
        },
    }
}

fn is_portable() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("portable.flag")))
        .is_some_and(|flag| flag.is_file())
}

#[tauri::command]
async fn check_for_update(app: tauri::AppHandle) -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        use tauri_plugin_updater::UpdaterExt;

        if is_portable() {
            return Ok(None);
        }
        return app
            .updater()
            .map_err(|error| error.to_string())?
            .check()
            .await
            .map(|update| update.map(|update| update.version))
            .map_err(|error| error.to_string());
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Ok(None)
    }
}

#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        use tauri_plugin_updater::UpdaterExt;

        if is_portable() {
            return Err("Portable copies update by downloading the latest portable ZIP.".into());
        }
        if let Some(update) = app
            .updater()
            .map_err(|error| error.to_string())?
            .check()
            .await
            .map_err(|error| error.to_string())?
        {
            update
                .download_and_install(|_, _| {}, || {})
                .await
                .map_err(|error| error.to_string())?;
            app.restart();
        }
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Err("In-app Windows updates are only available on Windows.".into())
    }
}

#[tauri::command]
fn open_android_update(app: tauri::AppHandle) -> Result<(), String> {
    app.opener()
        .open_url(
            "https://github.com/bliper2/Skynet/releases/latest/download/Skynet-Android.apk",
            None::<&str>,
        )
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn open_portable_download(app: tauri::AppHandle) -> Result<(), String> {
    app.opener()
        .open_url(
            "https://github.com/bliper2/Skynet/releases/latest/download/Skynet-Client-Windows-Portable.zip",
            None::<&str>,
        )
        .map_err(|error| error.to_string())
}
