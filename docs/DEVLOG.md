# Devlog

## 2026-12-26
- Created the project skeleton: protocol, agent, phone UI and docs.
- Compiled and ran successfully: `cargo run --release -p agent` builds and starts on `http://127.0.0.1:7878`.
- Build required two workarounds without root: `libdbus-sys` vendored feature, and `local-lib/libxdo.so` symlink for the linker.
- X11 session detected (`XDG_SESSION_TYPE=x11`) — capture and input should work.
- Not yet tested: actual screen capture, touch input, phone pairing over Tailscale. Update this log once those are verified.

## 2026-12-26 (v0.2)
- Merged touchdesk-v0.2: QR pairing, frame dedup, arrow keys, Delete, Ctrl+letter shortcuts
- Protocol: new `Ctrl { c: char }` message, new SpecialKey variants (Delete, Up, Down, Left, Right)
- Capture: `send_if_modified` — only sends changed screens over WebSocket
- Agent: QR code printed in terminal, pairing URL `host/#pair=token`
- Phone UI: arrow + Delete buttons, Copy/Paste/Cut/Undo/Select All, WSS support
- Build: `libdbus-sys` vendored moved to linux-target-specific deps, `qrcode` crate added
- Linker workaround still needed: `LIBRARY_PATH=local-lib cargo build --release -p agent`
