#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("RenART Animation requires Windows or Linux.")
}
#[cfg(any(windows, target_os = "linux"))]
#[path = "animation/app.rs"]
mod app;
#[cfg(any(windows, target_os = "linux"))]
#[path = "animation/art.rs"]
mod art;
#[cfg(any(windows, target_os = "linux"))]
mod controls;
#[cfg(any(windows, target_os = "linux"))]
#[path = "animation/desktop.rs"]
mod desktop;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod draw;
#[cfg(any(windows, target_os = "linux"))]
mod exchange;
#[cfg(any(windows, target_os = "linux"))]
#[path = "file_ui.rs"]
#[allow(dead_code)]
mod files;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod io;
#[cfg(any(windows, target_os = "linux"))]
#[path = "animation/output.rs"]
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
