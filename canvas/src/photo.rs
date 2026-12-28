#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(windows))]
fn main() {
    eprintln!("RenART Photo currently requires Windows.")
}
#[cfg(windows)]
#[path = "photo/app.rs"]
mod app;
#[cfg(windows)]
mod controls;
#[cfg(windows)]
#[path = "photo/desktop.rs"]
mod desktop;
#[cfg(windows)]
#[allow(dead_code)]
mod draw;
#[cfg(windows)]
mod file_ui;
#[cfg(windows)]
#[path = "photo/files.rs"]
mod files;
#[cfg(windows)]
#[allow(dead_code)]
mod io;
#[cfg(windows)]
#[path = "photo/wic.rs"]
mod wic;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    if let Err(e) = desktop::run() {
        app::message(0, &e, 0x10);
    }
}
