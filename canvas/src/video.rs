#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(windows))]
fn main() {
    eprintln!("RenART Video requires Windows.")
}
#[cfg(windows)]
#[path = "video/app.rs"]
mod app;
#[cfg(windows)]
#[path = "video/art.rs"]
mod art;
#[cfg(windows)]
mod controls;
#[cfg(windows)]
#[path = "video/desktop.rs"]
mod desktop;
#[cfg(windows)]
#[allow(dead_code)]
mod draw;
#[cfg(windows)]
#[path = "file_ui.rs"]
mod files;
#[cfg(windows)]
#[allow(dead_code)]
mod io;
#[cfg(windows)]
#[path = "video/media.rs"]
mod media;
#[cfg(windows)]
#[path = "video/sound.rs"]
mod sound;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    if let Err(e) = desktop::run() {
        app::message(0, &e, 0x10);
    }
}
