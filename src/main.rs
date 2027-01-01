#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod calc;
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
    // A second copy hands over to the first; one from sign-in does so quietly.
    let Some(show) = uninstall::claim(autostart::launched_at_startup()) else {
        return Ok(());
    };
    ui::run(scanner::scan()?, show)
}
