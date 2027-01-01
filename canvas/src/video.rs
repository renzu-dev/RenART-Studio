#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("RenART Video requires Windows or Linux.")
}
#[cfg(any(windows, target_os = "linux"))]
#[path = "video/app.rs"]
mod app;
#[cfg(any(windows, target_os = "linux"))]
#[path = "video/art.rs"]
mod art;
#[cfg(any(windows, target_os = "linux"))]
mod controls;
#[cfg(any(windows, target_os = "linux"))]
#[path = "video/desktop.rs"]
mod desktop;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod draw;
#[cfg(any(windows, target_os = "linux"))]
#[path = "file_ui.rs"]
mod files;
#[cfg(any(windows, target_os = "linux"))]
#[allow(dead_code)]
mod io;
#[cfg(any(windows, target_os = "linux"))]
#[path = "video/media.rs"]
mod media;
#[cfg(any(windows, target_os = "linux"))]
#[cfg_attr(windows, path = "video/sound.rs")]
#[cfg_attr(target_os = "linux", path = "video/linux.rs")]
mod sound;
#[cfg(any(windows, target_os = "linux"))]
mod win;
#[cfg(any(windows, target_os = "linux"))]
fn main() {
    if let Err(e) = desktop::run() {
        app::message(0, &e, 0x10);
    }
}
