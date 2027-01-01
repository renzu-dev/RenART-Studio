#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("RenART 3D requires Windows or Linux.")
}
#[cfg(any(windows, target_os = "linux"))]
#[path = "studio3d/app.rs"]
mod app;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod controls;
#[cfg(any(windows, target_os = "linux"))]
const REPEAT_KEYS: bool = false;
#[cfg(any(windows, target_os = "linux"))]
const EDITOR_NAME: &str = "RenART 3D";
#[cfg(any(windows, target_os = "linux"))]
#[path = "editor_window.rs"]
mod desktop;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod draw;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod exchange;
#[cfg(any(windows, target_os = "linux"))]
#[path = "file_ui.rs"]
#[allow(dead_code)]
mod files;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod io;
#[cfg(any(windows, target_os = "linux"))]
#[path = "studio3d/output.rs"]
mod output;
#[cfg(any(windows, target_os = "linux"))]
mod win;
#[cfg(any(windows, target_os = "linux"))]
fn main() {
    if let Err(e) = desktop::run() {
        app::message(0, &e, 0x10);
        std::process::exit(1)
    }
}
