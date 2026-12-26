# Auto-Update Strategy

**Status**: Draft · **Cluster**: C11 · **Priority**: P2  
**Last Updated**: 2026-07-07

## Context

Grapheon is distributed as:

- Rust crate (`cargo install grapheon-server`)
- Desktop binary (Electron, `dist/`)
- Docker image (`ghcr.io/<REDACTED>/grapheon`)

Distribution channels require different update mechanisms.

## Decision

We adopt a **poll-based auto-update** strategy:

1. **Rust crate**: Standard `cargo install` semantics (user-managed). No auto-update.
2. **Desktop binary**: Use [tauri-updater](https://tauri.app/plugin/updater/) (HTTP poll, public-key signed). Check every 6 hours on startup + background.
3. **Docker image**: Watchtower or renovate-robot for tag-based rolling. No in-app updater.

## Update Server

- `https://updates.grapheon.tailnet/{channel}/latest.json`
- Response format: `{ "version": "0.2.0", "url": "...", "signature": "..." }`
- Channels: `stable`, `beta`, `nightly`

## Rollback Safety

- Each update creates a backup of the previous binary in `~/.grapheon/backups/`
- Graceful rollback via `grapheon rollback --version 0.1.3`
- Automatic rollback on 3 consecutive crash-on-startup

## Open Items

- [ ] Tauri updater plugin integration in `desktop/`
- [ ] Update server deployment (Cloudflare Worker)
- [ ] Code signing key management (see `CODE_SIGNING.md`)
