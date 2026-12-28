<p align="center">
  <img src="assets/blinkr.png" alt="Blinkr icon" width="128">
</p>

<h1 align="center">Blinkr</h1>

<p align="center">A small, keyboard-first app launcher for Windows.<br>Press <b>Alt+Space</b>, type a few letters, press <b>Enter</b>.</p>

## Gallery

| All apps (Matrix) | Search (Synthwave) |
|---|---|
| ![All apps list](docs/screenshots/apps.png) | ![Search results](docs/screenshots/search.png) |
| **Settings (Ocean)** | **Edit layout (Amber)** |
| ![Settings page](docs/screenshots/settings.png) | ![Edit layout screen](docs/screenshots/layout.png) |

## Build and run

You need Windows and a recent stable [Rust toolchain](https://rustup.rs).

```powershell
git clone https://github.com/MappleID/blinkr.git
cd blinkr
cargo run --release
```

The built program is `target\release\blinkr.exe`. You can run it directly from then on.

## Keys

| Action | Input |
|---|---|
| Show or hide | Alt+Space |
| Search | Just type |
| Move through results | Up / Down |
| Switch All Apps / Recents | Tab, or click |
| Open the selected app | Enter, or click it |
| Hide an app from All Apps | Right-click it |
| Hide the window | Esc, or click outside it |
| Settings | Click the gear |
| Quit | Ctrl+Q |

If another program already uses Alt+Space (PowerToys Run, for example), Blinkr shows an error and stays open. Change that program's shortcut and start Blinkr again.

## Why it's good

- **Fast:** fuzzy search opens an app without the mouse or the Start menu.
- **Light:** 0% GPU use by Blinkr while scrolling and about 8 MB private RAM idle, on the [test PC](CHANGELOG.md).
- **Yours:** themes, fonts, window size and position, optional motion blur.
- **Built in Rust:** one native program with no runtime or garbage collector, memory-safe by default, and errors are returned instead of crashing.

See the [changelog](CHANGELOG.md) for what's new. Bundled fonts are under the [SIL Open Font License](assets/fonts).
