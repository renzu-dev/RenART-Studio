#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(windows))]
fn main() {
    eprintln!("RenART 3D requires Windows.")
}
#[cfg(windows)]
#[path = "studio3d/app.rs"]
mod app;
#[cfg(windows)]
#[allow(dead_code)]
mod controls;
#[cfg(windows)]
const REPEAT_KEYS: bool = false;
#[cfg(windows)]
const EDITOR_NAME: &str = "RenART 3D";
#[cfg(windows)]
#[path = "editor_window.rs"]
mod desktop;
#[cfg(windows)]
#[allow(dead_code)]
mod draw;
#[cfg(windows)]
#[allow(dead_code)]
mod exchange;
#[cfg(windows)]
#[path = "file_ui.rs"]
#[allow(dead_code)]
mod files;
#[cfg(windows)]
#[allow(dead_code)]
mod io;
#[cfg(windows)]
#[path = "studio3d/output.rs"]
mod output;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    if let Err(e) = desktop::run() {
        app::message(0, &e, 0x10);
        std::process::exit(1)
    }
}
