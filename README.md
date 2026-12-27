# Windows App Launcher

A small, keyboard-first app launcher for Windows. Press **Alt+Space**, type a few letters, press **Enter**.

## How to use it

### Build and run

You need Windows and a recent stable [Rust toolchain](https://rustup.rs).

```powershell
git clone https://github.com/MappleID/windows-app-launcher.git
cd windows-app-launcher
cargo run --release
```

The built program is `target\release\my-rust-app.exe`. You can run it directly from then on.

### Keys

| Action | Input |
|---|---|
| Show or hide the launcher | Alt+Space |
| Search | Just type |
| Move through results | Up / Down |
| Open the selected app | Enter, or click it |
| Hide | Esc, or click outside the window |
| Quit | Ctrl+Q |

The window is visible when the program first starts. After that it stays in the background until you press Alt+Space.

If another program already uses Alt+Space (PowerToys Run, for example), the launcher shows an error. The window then stays open and Esc quits. Close the other program or change its shortcut, then start the launcher again.

## Why it's good

- **Fast to use:** open an app without reaching for the mouse or digging through the Start menu.
- **Forgiving search:** fuzzy matching finds an app even if you only type some of its letters.
- **Stays out of the way:** no taskbar button, and it hides as soon as you launch something or click elsewhere.
- **Simple:** no settings to configure, and the code is small and split into one job per file.

## Why Rust

- **Native and light:** it compiles to a native program with no runtime to install and no garbage collector, which suits something that sits in the background all day.
- **Safe:** the compiler rules out whole classes of memory bugs. This project also avoids crashing on bad input by returning errors instead.
- **Good libraries:** [`eframe`/`egui`](https://github.com/emilk/egui) for the window, [`global-hotkey`](https://crates.io/crates/global-hotkey) for Alt+Space, [`fuzzy-matcher`](https://crates.io/crates/fuzzy-matcher) for search and [`open`](https://crates.io/crates/open) for launching.
- **Easy tooling:** Cargo handles building, testing and dependencies.

## Limits in v1.0

- It lists Start Menu shortcuts only, so some Microsoft Store apps don't appear.
- Apps are indexed at startup. Restart the launcher after installing something new.
- There are no icons, tray menu, settings or automatic start with Windows.
- It shows up to 8 results at a time.

## Development

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```
