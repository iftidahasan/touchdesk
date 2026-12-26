# Architecture

Phone browser <-- WebSocket (JPEG frames down, JSON input up) --> agent

- `crates/protocol`: message types
- `crates/agent`: capture thread, input thread, web server
- `web`: phone UI, embedded into the agent binary

Each machine runs its own agent with its own token. The phone keeps the device list.
