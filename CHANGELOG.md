# Changelog

## v1.4 (unreleased)

### Added
- **New apps appear without a restart:** the list is rescanned in the background each time the window is shown.
- **Run as administrator** (Ctrl+Shift+Enter) and **open file location** (Ctrl+O).
- **Calculator:** type a sum, press Enter to copy the result.

### Changed
- Search favours recently opened apps.
- Opening `blinkr.exe` while it is running shows that window instead of starting a second copy. Quit v1.3 or older before running this version, or opening it does nothing.

## v1.3 (2026-12-27)

Lists Store apps and games, and lets you choose the hotkey.

### Added
- **Store and packaged apps** in the list.
- **Game shortcuts:** Steam, Epic and similar `.url` shortcuts from the Start Menu and Desktop.
- **Configurable hotkey** in Settings. Alt+Space is still the default.
- **Uninstall button** at the end of the Settings list, with a confirm step.
- **Downloadable `blinkr.exe`** on each release, with a SHA-256 file.
- MIT license, supported Windows versions, and GitHub Actions checks.

### Before and after

| Measure | v1.2 | v1.3 |
|---|---:|---:|
| Store and packaged apps listed | 0 | 50 |
| `.url` game shortcuts listed | 0 | 22 |
| Time added to startup by listing Store apps | 0 s | about 0.7 s |
| Program size | 7.4 MB | 7.7 MB |
| Tests passing | 121 | 149 |

**How it was measured:** one Windows 11 PC, release build. App and game counts depend on what is installed.

### Not yet tested
- Launching a Store app or game from Blinkr.
- Recording a hotkey on a real keyboard, and a real uninstall.
- Windows 10.

## v1.2 (2026-12-27)

Much lighter on your PC, and you can now choose where the window opens and how big it is.

![Blinkr v1.1 compared with v1.2](docs/performance.svg)

### Added
- **Edit layout:** drag the window where it should open and resize it from the corner.
- **Window size:** width and height in Settings.
- **Motion blur:** optional softer scrolling, off by default.

### Changed
- The window is now drawn on the CPU instead of the graphics card.
- Frames are timed to the Windows compositor for smoother scrolling.
- `eframe` and `wgpu` were replaced by our own window loop and renderer.

### Performance

| Measure (lower is better) | v1.1 | v1.2 |
|---|---:|---:|
| GPU use by Blinkr while scrolling | 30.2% | 0.0% |
| Graphics card clock while scrolling | 2021 MHz | 519 MHz |
| Graphics card power while scrolling | 86 W | 24 W |
| Private RAM, idle | 115 MB | 8 MB |
| Video memory | 227 MB | 0 MB |
| CPU while scrolling (% of one core) | 137% | 30% |
| Program size | 15.3 MB | 7.4 MB |

**How it was measured:** one 12-second run of each version on a Ryzen 5 5600 and RTX 3060 Ti, Windows 11, 240 Hz main screen, with automated mouse-wheel scrolling. Results will differ on other PCs, and RAM and CPU vary between runs.

Windows' compositor still uses some GPU to show the window: 6.5% of a nearly idle card while scrolling v1.2.

### Not yet tested
- Touchpad scrolling.
- Screen readers.
