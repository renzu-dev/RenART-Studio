#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(windows))]
fn main() {
    eprintln!("RenART Vector requires Windows.")
}
#[cfg(windows)]
#[path = "vector/app.rs"]
mod app;
#[cfg(windows)]
#[path = "vector/art.rs"]
mod art;
#[cfg(windows)]
mod controls;
#[cfg(windows)]
const REPEAT_KEYS: bool = true;
#[cfg(windows)]
const EDITOR_NAME: &str = "RenART Vector";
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
#[path = "vector/output.rs"]
mod output;
#[cfg(windows)]
#[path = "vector/render.rs"]
mod render;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    if let Err(e) = desktop::run() {
        app::message(0, &e, 0x10);
        std::process::exit(1)
    }
}
