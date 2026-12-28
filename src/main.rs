#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod filter;
mod focus;
mod hidden;
mod hotkey;
mod icons;
mod launcher;
mod raster;
mod recents;
mod scanner;
mod search;
mod settings;
mod types;
mod ui;
mod uninstall;
mod window;

fn main() -> Result<(), types::AppError> {
    uninstall::mark_running();
    ui::run(scanner::scan()?)
}
