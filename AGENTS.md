# Instructions for AI coding agents

- Read docs/GOALS.md and docs/ARCHITECTURE.md before changing code.
- Keep OS-specific code inside `capture.rs` and `input.rs`.
- Before committing: `cargo fmt --all`, `cargo clippy --all-targets`, `cargo test`.
- Never weaken authentication, change the localhost default, or add remote shell features without asking.
- Never commit `.td-token`.
- Add a dated entry to docs/DEVLOG.md for each meaningful change. Record only what actually happened.
