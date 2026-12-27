#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod focus;
mod hotkey;
mod launcher;
mod scanner;
mod search;
mod types;
mod ui;

fn main() -> Result<(), types::AppError> {
    ui::run(scanner::scan()?)
}
