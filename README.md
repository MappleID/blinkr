<p align="center">
  <img src="assets/blinkr.png" alt="Blinkr icon" width="128">
</p>

<h1 align="center">Blinkr</h1>

<p align="center">A small, keyboard-first app launcher for Windows.<br>Press <b>Alt+Space</b>, type a few letters, press <b>Enter</b>.</p>

## Download

Get [**blinkr.exe**](https://github.com/MappleID/blinkr/releases/latest/download/blinkr.exe) from the latest release and run it. That one file is all you need: there is nothing else to install and no .zip to unpack. There is no installer, so put it somewhere it can stay before turning on the startup option.

To check the download, save [blinkr.exe.sha256](https://github.com/MappleID/blinkr/releases/latest/download/blinkr.exe.sha256) in the same folder and run this in PowerShell there. It should print `True`:

```powershell
(Get-FileHash .\blinkr.exe -Algorithm SHA256).Hash -eq (-split (Get-Content .\blinkr.exe.sha256))[0]
```

The exe is not code-signed, so Windows SmartScreen will likely warn you the first time. If you trust the download, choose **More info**, then **Run anyway**. If Smart App Control is turned on (Windows 11), it may block Blinkr with no such option.

## Supported Windows versions

| Windows | Status |
|---|---|
| Windows 11, 64-bit | Tested |
| Windows 10, 64-bit | Should work (the Rust toolchain and libraries support it), but not tested |
| Windows 11 on ARM | Should work through x64 emulation, but not tested |
| Windows 10 on ARM, older or 32-bit Windows | Not supported |

## What it lists

- Start Menu shortcuts.
- Microsoft Store and other packaged apps.
- Game shortcuts (`.url` files from Steam, Epic and other launchers) on the Start Menu or Desktop.

The list is refreshed each time the window is shown, so newly installed apps appear without a restart. Store apps are listed again only after one seems to have been installed or removed, and otherwise every 10 minutes at most. Searches favour apps you opened recently.

## Calculator

Type a sum such as `12*(3+4)` to see the result, and press Enter to copy it. It knows `+ - * / % ^` (`%` is the remainder), parentheses and decimals written with a point.

## Gallery

| All apps (Matrix) | Search (Synthwave) |
|---|---|
| ![All apps list](docs/screenshots/apps.png) | ![Search results](docs/screenshots/search.png) |
| **Settings (Ocean)** | **Edit layout (Amber)** |
| ![Settings page](docs/screenshots/settings.png) | ![Edit layout screen](docs/screenshots/layout.png) |

## Build from source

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
| Show or hide | Alt+Space (change it in Settings) |
| Search | Just type |
| Move through results | Up / Down |
| Switch All Apps / Recents | Tab, or click |
| Open the selected app | Enter, or click it |
| Run it as administrator | Ctrl+Shift+Enter |
| Open its file location | Ctrl+O |
| Copy a calculator result | Enter, or click it |
| Hide an app from All Apps | Right-click it |
| Hide the window | Esc, or click outside it |
| Settings | Click the gear |
| Quit | Ctrl+Q |

Only one Blinkr runs at a time: opening `blinkr.exe` again shows the window of the one already running. If that one runs as administrator and cannot be reached, a second window opens instead. Run as administrator works for desktop programs, not for Store apps or game shortcuts. Open file location selects the app's shortcut in Explorer; Store apps have none.

The show/hide hotkey defaults to Alt+Space. If another program already uses your hotkey (PowerToys Run uses Alt+Space, for example), Blinkr shows an error and stays open. Pick a different hotkey in Settings, or change the other program's shortcut and start Blinkr again.

## Settings and uninstall

Settings are saved in `%APPDATA%\blinkr`.

To remove Blinkr, use the red **Uninstall** button at the bottom of the settings list. It removes the startup entry, Blinkr's settings files and `blinkr.exe`.

## Why it's good

- **Fast:** fuzzy search opens an app without the mouse or the Start menu.
- **Light:** 0% GPU use by Blinkr while scrolling and about 8 MB private RAM idle, on the [test PC](CHANGELOG.md).
- **Yours:** themes, fonts, window size and position, optional motion blur.
- **Built in Rust:** one native program with no runtime or garbage collector, memory-safe by default, and errors are returned instead of crashing.

See the [changelog](CHANGELOG.md) for what's new. Blinkr is released under the [MIT License](LICENSE). The bundled fonts are not covered by it; they stay under the [SIL Open Font License](assets/fonts). Each release also has a [blinkr-licenses.txt](https://github.com/MappleID/blinkr/releases/latest/download/blinkr-licenses.txt) with the notices for the fonts and libraries built into the exe.
