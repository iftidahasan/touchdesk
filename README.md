# TouchDesk

Control your own Linux (X11) and Windows machines from a phone browser, with touch and keyboard. Written in Rust.

**Status:** early prototype (v0.1).

## Run

Kali / Debian build dependencies:

    sudo apt install build-essential pkg-config libclang-dev libxcb1-dev libxrandr-dev \
      libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libxdo-dev

Install Rust from https://rustup.rs, then run from the repo root:

    cargo run --release -p agent

For phone access, install Tailscale on both and bind to the machine's Tailscale IP:

    TD_BIND=100.x.y.z:7878 cargo run --release -p agent

PowerShell: $env:TD_BIND="100.x.y.z:7878"; cargo run --release -p agent

Open `http://100.x.y.z:7878` on the phone, tap **+ Device**, paste the token.

## Build notes

On Kali/Debian without root, the linker needs `libxdo.so` (dev symlink). The runtime library `libxdo.so.3` may exist but `libxdo.so` may not. Workaround: create `local-lib/libxdo.so` → `/usr/lib/x86_64-linux-gnu/libxdo.so.3` and run with `LIBRARY_PATH=local-lib cargo run --release -p agent`. The `libdbus-sys` crate uses `features = ["vendored"]` so it builds from source without `pkg-config`.
