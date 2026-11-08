# CLAUDE.md — Grapheon Agent Guide

> This is the **Grapheon** repo. All crates, binaries, launchd plist, and env vars use the Grapheon prefix. The `TRACERA_API_URL` env var is honored as a deprecated alias for `GRAPHEON_API_URL` for back-compat.

## Working Directory
`/Users/<REDACTED>/CodeProjects/Phenotype/repos/Grapheon`

## Commands

### Build
```bash
cargo build --workspace                                       # all 6 crates (server, edge, mcp, nats, neo4j, minio)
cargo build --release --bin grapheon-server                   # release binary
just deploy                                                    # build + install + reload launchd
```

### Test
```bash
cargo test --workspace
cargo test -p grapheon-server
just test                                                      # alias
```

### Lint / Format
```bash
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
just lint
```

### Run locally
```bash
just dev              # DATABASE_URL=sqlite:///tmp/g.db GRAPHEON_BIND_ADDR=127.0.0.1:8080
just deploy           # install to ~/CodeProjects/Phenotype/Data/grapheon/, reload launchd
just live-log         # tail launchd stdout/stderr
just live             # full live access (Tailscale)
```

## Key Conventions
- Rust workspace with **6 members**:
  - `grapheon-server` — main REST + AI-DD endpoints
  - `grapheon-edge` — Cloudflare Worker edge adapter
  - `graphtron-mcp` (legacy crate name retained for binary stability) — MCP stdio server
  - `grapheon-nats` — NATS event bus (SG-D)
  - `grapheon-neo4j` — Neo4j adapter (SG-C)
  - `grapheon-minio` — S3/MinIO raw payload storage (SG-H)
- Python SDK at `src/tracertm/` — hexagonal architecture (domain + ports + adapters)
- Frontend at `frontend/` — uses Bun, not npm
- Database: SQLite via sqlx (Postgres + Neo4j supported via `grapheon-store` trait)
- All API inputs use serde validation
- New features need tests in the `tests/` tree
- AI-DD mirror: `claims_graph.py` in `thegent/` writes to `GRAPHEON_API_URL` (legacy `TRACERA_API_URL` is a deprecated alias)

## Service Configuration

```bash
GRAPHEON_BIND_ADDR=0.0.0.0:8080          # listen interface (default 127.0.0.1)
GRAPHEON_API_URL=http://localhost:8080   # mirror endpoint for AI-DD writes (default)
DATABASE_URL=sqlite://./grapheon.db       # storage backend (also: sqlite:///:memory:, postgres://, neo4j://)
RUST_LOG=info                            # tracing filter
```

## Agent Protocol
- Use git worktrees for parallel feature work (`git worktree add ../grapheon-feature-x -b feature/x`)
- Always run `cargo test --workspace` before pushing
- Document FR-IDs in commit messages when applicable
- Check `AGENTS.md` for full architecture context
- See `SG_A_THROUGH_L.md` for soft-goal trigger conditions + activation instructions

## Compliance
This repo is part of the Phenotype governance program. See `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` (compliance score: 95%) and `../PHENOTYPE_GOVERNANCE.md` (cross-project scorecard + soft-goal paradigm + cross-project consumption matrix).
