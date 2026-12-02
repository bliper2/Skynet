#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = skynet_client_lib::run() {
        #[cfg(windows)]
        show_startup_error(&error.to_string());
        #[cfg(not(windows))]
        eprintln!("Skynet failed to start: {error}");
    }
}

#[cfg(windows)]
fn show_startup_error(message: &str) {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            window: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            kind: u32,
        ) -> i32;
    }

    let text: Vec<u16> = std::ffi::OsStr::new(&format!("Skynet could not start.\n\n{message}"))
        .encode_wide()
        .chain(Some(0))
        .collect();
    let caption: Vec<u16> = std::ffi::OsStr::new("Skynet startup error")
        .encode_wide()
        .chain(Some(0))
        .collect();

    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10);
    }
}
