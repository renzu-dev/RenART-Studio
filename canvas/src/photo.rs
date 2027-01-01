#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("RenART Photo currently requires Windows or Linux.")
}
#[cfg(any(windows, target_os = "linux"))]
#[path = "photo/app.rs"]
mod app;
#[cfg(any(windows, target_os = "linux"))]
mod controls;
#[cfg(any(windows, target_os = "linux"))]
#[path = "photo/desktop.rs"]
mod desktop;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod draw;
#[cfg(any(windows, target_os = "linux"))]
mod file_ui;
#[cfg(any(windows, target_os = "linux"))]
#[path = "photo/files.rs"]
mod files;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod io;
#[cfg(any(windows, target_os = "linux"))]
#[cfg_attr(windows, path = "photo/wic.rs")]
#[cfg_attr(target_os = "linux", path = "photo/linux.rs")]
mod wic;
#[cfg(any(windows, target_os = "linux"))]
mod win;
#[cfg(any(windows, target_os = "linux"))]
fn main() {
    if let Err(e) = desktop::run() {
        app::message(0, &e, 0x10);
    }
}
