# Blinkr

A small, keyboard-first app launcher for Windows. Press **Alt+Space**, type a few letters, press **Enter**.

## How to use it

### Build and run

You need Windows and a recent stable [Rust toolchain](https://rustup.rs).

```powershell
git clone <this repository's URL> blinkr
cd blinkr
cargo run --release
```

The built program is `target\release\blinkr.exe`. You can run it directly from then on.

### App lists

Before you type, the launcher shows one of two lists, with an icon next to each app:

- **All Apps:** everything A to Z, leaving out uninstallers and help links.
- **Recents:** up to 10 apps you opened from the launcher, newest first.

Right-click an app in All Apps to hide it from that list. Click a tab or press **Tab** to switch. Typing searches every app and shows the best 8 matches.

### Settings

Click the gear to change:

- **Theme:** Matrix (default), Amber, Ice or Graphite, or the gradients Synthwave, Sunset and Ocean.
- **Font:** Share Tech Mono (default), VT323, Audiowide, Bubblegum Sans, Standard, Monospace or Segoe UI.
- **Text size.**
- **Start when Windows starts.**
- **Show uninstallers and help links.**
- **Hide Windows tools**, such as Control Panel and Task Manager.
- **Restore all** apps you hid. With startup on, the launcher starts hidden when you sign in, so Alt+Space works without opening a terminal.

Turn it on from the release build (`cargo run --release`). Windows remembers where the program is, so if you move or delete it (`cargo clean` deletes it), turn the option on again.

### Keys

| Action | Input |
|---|---|
| Show or hide the launcher | Alt+Space |
| Search | Just type |
| Move through results | Up / Down |
| Switch All Apps / Recents | Tab, or click |
| Open the selected app | Enter, or click it |
| Hide | Esc, or click outside the window |
| Open settings | Click the gear beside the search box |
| Quit | Ctrl+Q |

The window is visible when the program first starts. After that it stays in the background until you press Alt+Space.

If another program already uses Alt+Space (PowerToys Run, for example), the launcher shows an error. The window then stays open and Esc quits. Close the other program or change its shortcut, then start the launcher again.

## Why it's good

- **Fast to use:** open an app without reaching for the mouse or digging through the Start menu.
- **Forgiving search:** fuzzy matching finds an app even if you only type some of its letters.
- **Stays out of the way:** no taskbar button, and it hides as soon as you launch something or click elsewhere.
- **Simple:** only a few settings, and the code is small and split into one job per file.

## Why Rust

- **Native and light:** it compiles to a native program with no runtime to install and no garbage collector, which suits something that sits in the background all day.
- **Safe:** the compiler rules out whole classes of memory bugs. This project also avoids crashing on bad input by returning errors instead.
- **Good libraries:** [`eframe`/`egui`](https://github.com/emilk/egui) for the window, [`global-hotkey`](https://crates.io/crates/global-hotkey) for Alt+Space, [`fuzzy-matcher`](https://crates.io/crates/fuzzy-matcher) for search and [`open`](https://crates.io/crates/open) for launching.
- **Easy tooling:** Cargo handles building, testing and dependencies.

## Limits

- It lists Start Menu shortcuts only, so some Microsoft Store apps don't appear.
- Apps are indexed at startup. Restart the launcher after installing something new.
- There is no tray menu, and you can't pin favourites yet.

## Development

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## Font licences

Share Tech Mono, VT323, Audiowide and Bubblegum Sans are built into the program and used under the SIL Open Font License. The licence texts are in [`assets/fonts`](assets/fonts).
