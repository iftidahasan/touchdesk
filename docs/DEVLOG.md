# Devlog

## 2026-12-26
- Created the project skeleton: protocol, agent, phone UI and docs.
- Compiled and ran successfully: `cargo run --release -p agent` builds and starts on `http://127.0.0.1:7878`.
- Build required two workarounds without root: `libdbus-sys` vendored feature, and `local-lib/libxdo.so` symlink for the linker.
- X11 session detected (`XDG_SESSION_TYPE=x11`) — capture and input should work.
- Not yet tested: actual screen capture, touch input, phone pairing over Tailscale. Update this log once those are verified.
