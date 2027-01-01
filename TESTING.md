# v1.4: what to do next

Before testing, quit any older Blinkr (Ctrl+Q), or the new one just exits.
Build: `cargo run --release`.

## Test by hand
- [ ] Ctrl+O opens Explorer with the shortcut selected. Not confirmed: no folder window would open from the test shell.
- [ ] Ctrl+Shift+Enter: accept the admin prompt once, decline once (Blinkr should stay open).
- [ ] Install and remove a Store app while Blinkr is running. It should update on the next open, at the latest after 10 minutes.
- [ ] Run Blinkr as administrator, then open it normally: a second window should appear and report the hotkey is in use.
- [ ] With "start with Windows" on, sign out and in: it starts hidden.

## Already checked in the running app
Calculator and copy, Esc, opening the exe twice (one copy), a new Start Menu shortcut appearing and disappearing.

## Release when the list passes
1. Date the v1.4 entry in `CHANGELOG.md`.
2. Merge `v1.4` into `main`.
3. `git tag v1.4` and push the tag. GitHub builds and publishes the release.

## Later ideas
- Retry an icon that failed to load without restarting.
- CPU per window open is slightly above v1.3 (about 25-77 ms against 11-23 ms).
- Idle memory measured 12-15 MB for both v1.3 and v1.4; the changelog figure is about 8 MB.
