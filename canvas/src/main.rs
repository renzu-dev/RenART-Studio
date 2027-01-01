#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(any(windows, target_os = "linux")))]
fn main() {
    eprintln!("The RenART Canvas desktop app currently requires Windows or Linux. Use renart-core for headless editing on other platforms.");
}
#[cfg(any(windows, target_os = "linux"))]
mod adjust;
#[cfg(any(windows, target_os = "linux"))]
mod commands;
#[cfg(any(windows, target_os = "linux"))]
mod controls;
#[cfg(any(windows, target_os = "linux"))]
mod demo;
#[cfg(any(windows, target_os = "linux"))]
mod desktop;
#[cfg(any(windows, target_os = "linux"))]
mod dock;
#[cfg(any(windows, target_os = "linux"))]
mod draw;
#[cfg(any(windows, target_os = "linux"))]
mod editor;
#[cfg(any(windows, target_os = "linux"))]
mod exchange;
#[cfg(any(windows, target_os = "linux"))]
mod icons;
#[cfg(any(windows, target_os = "linux"))]
mod input;
#[cfg(any(windows, target_os = "linux"))]
mod inspector;
#[cfg(any(windows, target_os = "linux"))]
mod io;
#[cfg(any(windows, target_os = "linux"))]
mod panel;
#[cfg(all(test, any(windows, target_os = "linux")))]
mod tests;
#[cfg(any(windows, target_os = "linux"))]
mod ui;
#[cfg(any(windows, target_os = "linux"))]
mod win;
#[cfg(any(windows, target_os = "linux"))]
mod workspace;
#[cfg(any(windows, target_os = "linux"))]
fn main() {
    if let Err(e) = desktop::run() {
        win::info(0, &e, 0x10);
        std::process::exit(1)
    }
}
