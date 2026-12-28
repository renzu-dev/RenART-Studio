#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(windows))]
fn main() {
    eprintln!("The RenART Canvas desktop app currently requires Windows. Use renart-core for headless editing on other platforms.");
}
#[cfg(windows)]
mod adjust;
#[cfg(windows)]
mod commands;
#[cfg(windows)]
mod controls;
#[cfg(windows)]
mod demo;
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod dock;
#[cfg(windows)]
mod draw;
#[cfg(windows)]
mod editor;
#[cfg(windows)]
mod exchange;
#[cfg(windows)]
mod icons;
#[cfg(windows)]
mod input;
#[cfg(windows)]
mod inspector;
#[cfg(windows)]
mod io;
#[cfg(windows)]
mod panel;
#[cfg(all(test, windows))]
mod tests;
#[cfg(windows)]
mod ui;
#[cfg(windows)]
mod win;
#[cfg(windows)]
mod workspace;
#[cfg(windows)]
fn main() {
    if let Err(e) = desktop::run() {
        win::info(0, &e, 0x10);
        std::process::exit(1)
    }
}
