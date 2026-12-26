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

PowerShell: `$env:TD_BIND="100.x.y.z:7878"; cargo run --release -p agent`

Open `http://100.x.y.z:7878` on the phone, tap **+ Device**, paste the token.

## Secure access and QR pairing

Enable HTTPS certificates in the Tailscale admin console (DNS page), then:

    sudo tailscale serve --bg 7878
    TD_URL=https://<machine>.<tailnet>.ts.net cargo run --release -p agent

The agent stays on localhost. Scan the QR code with the phone camera.

If linking fails on `-lxdo`, install `libxdo-dev`.

## Controls

Tap: click. Hold: right click. Drag: drag. Two fingers: scroll or zoom.
