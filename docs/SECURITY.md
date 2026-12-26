# Security

Anyone with the token and network access can control the machine.

- Traffic is plain HTTP. Use it only over Tailscale or another encrypted tunnel. Never port-forward it.
- Tokens are stored in the phone browser's local storage.
- To revoke: delete `.td-token` and restart the agent.
