# Grapheon

**Agent-native, multi-view requirements traceability and project-management system.**

Grapheon (formerly **Tracera**) is a claims-graph store and service that keeps
requirements, evidence, sprints, teams, and code linked in one queryable graph.
It exists so that humans and AI agents can answer the questions that ordinary
issue trackers cannot: *which requirement does this change touch, what is the
blast radius, how confident are we in each link, and does the implementation
still satisfy the spec?* The server exposes those answers as HTTP endpoints,
an MCP tool surface, and a CLI, backed by a SQL-backed graph with evidence
storage.

> **Rename note.** The project was renamed Tracera → Grapheon on 2026-07-14.
> All new code uses the `GRAPHEON_` environment prefix; the legacy `TRACERA_*`
> aliases are still read for back-compat. Some artifacts (crate names, the
> remote URL, `bin/tracera`) still carry the old name — see
> [Repository status](#repository-status) for the exact state.

---

## Table of contents

- [What it is](#what-it-is)
- [Key capabilities](#key-capabilities)
- [Repository layout](#repository-layout)
- [Quickstart](#quickstart)
  - [Rust service + MCP server](#rust-service--mcp-server)
  - [Python package](#python-package)
  - [Frontend](#frontend)
  - [Docker Compose](#docker-compose)
- [API surface](#api-surface)
- [Configuration](#configuration)
- [Development](#development)
- [Documentation map](#documentation-map)
- [Repository status](#repository-status)
- [Contributing](#contributing)
- [License](#license)

---

## What it is

Grapheon models a software program as a **claims graph**: artifacts
(requirements, specs, issues, tests, commits, evidence) are nodes, and typed
links between them are edges. On top of that graph it provides:

- a multi-view **traceability** layer (forward and reverse impact),
- a **coverage matrix** over requirements × evidence,
- **confidence scoring** for individual links,
- **spec-first governance** checks that flag implementation drift,
- **blast-radius** analysis for a proposed change,
- **evidence**, **SDLC/PM** (sprints, stories), and **org-intel** (teams,
  metrics) domains.

The same graph is served through three client surfaces — HTTP (`/api/v1/*`),
MCP (stdio), and a CLI — so an IDE agent, a shell script, and a web UI can all
read and mutate the same state.

## Key capabilities

| Capability | Surface | Description |
|---|---|---|
| Coverage matrix | `POST /api/v1/coverage-matrix` | Requirement × evidence coverage across a set of sources/targets |
| Forward impact | `GET /api/v1/impact/forward/{artifact_id}` | Every artifact downstream of a node |
| Reverse impact | `GET /api/v1/impact/reverse/{artifact_id}` | Every artifact upstream of a node |
| Blast radius | `POST /api/v1/impact/blast-radius`, `POST /api/v1/blast-radius` | Scored impact of a proposed change |
| Confidence scoring | `POST /api/v1/confidence` | Per-link confidence for traceability assertions |
| Spec-first governance | `POST /api/v1/governance/spec-check` | Does the tree still satisfy the spec? |
| Code trace | `GET /api/v1/code-trace/{component_id}` | Component → requirement linkage |
| Issue ingestion | `POST /api/v1/ingest/github`, `POST /api/v1/ingest/jira` | Normalize external tracker items into the graph |
| Evidence store | `GET/POST /api/v1/evidence` | Immutable evidence records backing links |
| SDLC / PM | `/api/v1/sdlc-pm/*` | Sprints, stories, and their trace links |
| Org intelligence | `/api/v1/org-intel/*` | Teams, ownership, and metrics views |
| Comments | `/api/v1/items/{id}/comments` | Threaded discussion on graph items |
| MCP tools | `tracertm-mcp` (stdio) | The graph exposed to Claude/Codex/etc. as MCP tools |
| CLI | `bin/tracera` (Node), `rtm`/`tracertm` (Python) | Scriptable access to the same API |

## Repository layout

Grapheon is a polyglot monorepo: Rust services, a Python package, and a
TypeScript frontend.

| Path | Language | Role |
|---|---|---|
| `crates/tracera-server/` | Rust | Axum HTTP service; owns the DB schema and `migrations/` (Postgres) + `migrations-sqlite/` |
| `crates/tracertm-mcp/` | Rust | MCP stdio server binary (`tracertm-mcp`) |
| `crates/tracera-edge/` | Rust (cdylib) | Cloudflare Worker edge API (`worker` crate) |
| `crates/grapheon-server/` | Rust | Source tree for the target `grapheon-server` binary (see [status](#repository-status)) |
| `crates/grapheon-minio/`, `grapheon-nats/`, `grapheon-neo4j/` | Rust | Storage/messaging adapters over `grapheon-store` (not yet workspace members) |
| `src/tracertm/` | Python 3.13 | `tracertm` package: `api/`, `repositories/`, `services/` |
| `frontend/` | TypeScript | Bun workspace: `apps/web`, `apps/desktop`, `packages/types`, `packages/api-client` |
| `bin/tracera` | Node | Dogfooding CLI wrapping the REST API |
| `docs/` | Markdown | Governance, specs, ADRs, FR/NFR catalogs, runbooks (see [docs map](#documentation-map)) |
| `deploy/` | YAML/Caddy | Kubernetes chart + self-host Compose stack |
| `alembic/` | Python | Alembic migration environment for the SQL schema |
| `scripts/`, `packaging/`, `preserve/` | mixed | Provisioning, packaging, and preserved artifacts |

> **Crate naming.** The Cargo workspace currently lists `tracera-server`,
> `tracertm-mcp`, and `tracera-edge` (`Cargo.toml`). The `grapheon-*` crates
> live under `crates/` but are not yet members; they are the intended
> post-rename home and are built individually, not by `cargo build --workspace`.

## Quickstart

### Rust service + MCP server

Requires Rust **1.85+** (`rust-toolchain.toml`) and [`just`](https://github.com/casey/just).

```bash
# Fetch deps
just fetch

# Build the whole workspace (debug)
just build

# Build release binaries (tracera-server, tracertm-mcp)
cargo build --release --workspace

# Run the HTTP service on 127.0.0.1:8080 with a local SQLite DB
DATABASE_URL="sqlite:///tmp/grapheon-dev.db" \
GRAPHEON_BIND_ADDR="127.0.0.1:8080" \
RUST_LOG=info \
cargo run --bin tracera-server
```

Verify it is up:

```bash
curl -sS http://127.0.0.1:8080/health
curl -sS http://127.0.0.1:8080/evidence
```

`just` is the canonical task runner. Run `just` with no arguments to list
every recipe. Common ones:

| Recipe | Effect |
|---|---|
| `just build` / `just build-all` | Debug workspace build / release workspace build |
| `just test` / `just test-nextest` | `cargo test --workspace` / `cargo nextest run` |
| `just lint` / `just format` | `cargo clippy -D warnings` / `cargo fmt --check` |
| `just dev` / `just dev-watch` | Run the dev server / run with `cargo-watch` |
| `just fuzz` / `just mutation` | `cargo fuzz` harness / `cargo-mutants` |
| `just deploy` / `just restart` / `just stop` | launchd (macOS) install + (re)load |
| `just live-log` | Tail the service logs |
| `just status` | Health, evidence count, and endpoint summary |

`Makefile` and `Taskfile.yml` are thin shims that mirror the same recipes for
environments without `just`.

### Python package

Requires Python **3.13+**. The dependency set is declared in `pyproject.toml`
and locked in `uv.lock` — the two must stay in sync.

```bash
uv sync --extra dev          # or: python -m venv .venv && uv pip install -e ".[dev]"
source .venv/bin/activate

# Console scripts declared in pyproject.toml
rtm --help                   # tracertm.cli:app
tracertm-mcp                 # tracertm.mcp:run_server
```

> **Current state:** the `src/tracertm/` package is a partial skeleton
> (`api/`, `repositories/`, `services/` exist; the package root, `cli.py`,
> `mcp.py`, and `api/main.py` do not yet). See
> [Repository status](#repository-status) before relying on the Python
> entry points — the Rust `tracertm-mcp` binary is the working MCP server.

There is no `requirements.txt`; `docs/quickstart.md` predates the uv/lockfile
layout. Use `pyproject.toml` + `uv.lock`.

### Frontend

Requires Bun (lockfile: `frontend/bun.lock`).

```bash
cd frontend
bun install
bun run build        # builds apps/web
bun run dev          # dev server
bun run desktop      # Electron desktop app
bun run typecheck    # packages/types + packages/api-client
```

### Docker Compose

`docker-compose.yml` runs Postgres 17 plus the server:

```bash
docker compose up --build
# Postgres on :5432, server backend on :8080
```

For a self-hosted stack (Caddy + Compose) see `deploy/selfhost/README.md`;
for Kubernetes see `deploy/kubernetes/`.

## API surface

Operational probes (no auth): `GET /health`, `GET /ready`, `GET /healthz`,
`GET /readyz`.

Authenticated business routes live under `/api/v1` and cover: auth, evidence,
impact/traceability, SDLC-PM, org-intel, ingestion, and comments. The full,
grouped list is in [`docs/API_REFERENCE.md`](docs/API_REFERENCE.md) and the
mount/unmount status plus FR→route→test linkage is in
[`docs/governance/policy/endpoint_traceability_map.md`](docs/governance/policy/endpoint_traceability_map.md).
As of the June 2026 recovery pass the contract is **24 business routes + 2
probes**, of which 17 are mounted and 8 have router code that is not yet
included by the app factory — treat the latter as unstable.

All `/api/v1/*` routes require a bearer JWT unless documented otherwise.

## Configuration

All environment variables use the `GRAPHEON_` prefix. Legacy `TRACERA_*`
aliases are honored but deprecated.

| Variable | Purpose |
|---|---|
| `GRAPHEON_BIND_ADDR` | HTTP bind address (e.g. `127.0.0.1:8080`) |
| `GRAPHEON_PORT` / `GRAPHEON_HOST` | Alternate bind controls |
| `GRAPHEON_API_URL` | Base URL used by out-of-process clients |
| `GRAPHEON_DB` / `DATABASE_URL` | Database DSN (SQLite or Postgres) |
| `GRAPHEON_JWT_SECRET` | JWT signing secret (required for `/api/v1/*`) |
| `GRAPHEON_JWT_AUDIENCE` | Expected JWT audience (e.g. `grapheon-api`) |
| `GRAPHEON_JWT_ISSUER` | Expected JWT issuer (e.g. `grapheon`) |
| `GRAPHEON_TOKEN` / `GRAPHEON_KEY` | Service credentials for upstream calls |
| `GRAPHEON_USER` / `GRAPHEON_PASS` | Basic-auth credentials where applicable |
| `GRAPHEON_DATA` / `GRAPHEON_LOGS` | Data and log directories |
| `RUST_LOG` | Rust tracing filter (e.g. `info`, `debug`) |

Never commit secrets. Production secrets belong in the launchd plist
`EnvironmentVariables` block or an external secret manager — not in source.

## Development

Rust:

```bash
cargo build --workspace          # debug build
cargo test  --workspace          # tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

Python (via [Poe](https://poethepoet.natn.io/), configured in `pyproject.toml`):

```bash
uv run poe lint                  # ruff check --fix .
uv run poe type-check            # ty check src/
uv run poe arch-check            # tach check (import boundaries)
uv run poe bandit                # bandit -r src/
uv run poe pip-audit             # dependency audit
uv run poe security              # semgrep security rules
uv run poe test                  # pytest
uv run poe test-cov              # pytest --cov=src/tracertm
uv run poe quality               # full quality gate
uv run poe all                   # quality + coverage
```

CI (`.github/workflows/`) runs a language-detecting pipeline: only Rust,
Python, TypeScript, and infra jobs for changed paths, plus CodeQL, OpenSSF
Scorecard, Trunk, and dedicated release workflows for crates, desktop, and
distribution.

## Documentation map

`docs/` is large (tens of thousands of generated spec/FR/NFR stub files).
Start with the maintained entry points:

| Document | Contents |
|---|---|
| [`docs/quickstart.md`](docs/quickstart.md) | Bootstrap, JWT env, smoke curls |
| [`docs/API_REFERENCE.md`](docs/API_REFERENCE.md) | Endpoint paths grouped by domain |
| [`docs/FEATURE_INVENTORY.md`](docs/FEATURE_INVENTORY.md) | Migration-safety oracle: every capability that ever existed |
| [`docs/functional_requirements.md`](docs/functional_requirements.md) | Functional requirement catalog |
| [`docs/traceability.md`](docs/traceability.md) | FR → endpoint → test mapping |
| [`docs/user-journeys.md`](docs/user-journeys.md) | End-to-end user journeys |
| [`docs/01-getting-started/`](docs/01-getting-started/) | Getting-started + CLI tutorial |
| [`docs/04-guides/`](docs/04-guides/) | Developer, deployment, and MCP/CLI/API matrix guides |
| [`docs/06-api-reference/`](docs/06-api-reference/) | API reference index and contract status |
| [`docs/adr/`](docs/adr/) | Architecture Decision Records (MADR) |
| [`docs/governance/`](docs/governance/) | Governance policy and endpoint traceability map |
| [`docs/security/`](docs/security/), `docs/observability/`, `docs/ops/` | Hardening, telemetry, and operations notes |
| `docs/fr/`, `docs/nfr/`, `docs/specs/`, `docs/runbooks/`, `docs/wiki/`, `docs/tutorials/`, `docs/graph/`, `docs/adrs/` | Large generated FR/NFR/spec/runbook sets (sampled, not hand-maintained) |

Repo-level agent instructions live in [`AGENTS.md`](AGENTS.md) and
[`CLAUDE.md`](CLAUDE.md). Security policy is in [`SECURITY.md`](SECURITY.md).
Soft-goal activation conditions are in [`SG_A_THROUGH_L.md`](SG_A_THROUGH_L.md).

## Repository status

This repository is **archived** — the configured remote is
`https://github.com/KooshaPari/zz-archive-grapheon.git`, and the formerly
published `KooshaPari/Grapheon` URL no longer resolves. It preserves the
Grapheon/Tracera work; it is not an active development target.

Known gaps to be aware of before using or extending it:

1. **Binary name drift.** `just`/`Taskfile.yml` target a `grapheon-server`
   binary that is not a member of the current Cargo workspace. The workspace
   builds `tracera-server` and `tracertm-mcp`; `crates/grapheon-server/` holds
   source but no `Cargo.toml`. Use `cargo run --bin tracera-server` until the
   rename is completed.
2. **Python package is a skeleton.** `src/tracertm/` has no root `__init__.py`,
   `cli.py`, `mcp.py`, or `api/main.py`, so the declared `rtm` / `tracertm` /
   `tracertm-mcp` console scripts do not currently resolve. The Rust
   `tracertm-mcp` binary is the working MCP server.
3. **Unmounted routers.** Eight `/api/v1` routers exist in source but are not
   mounted by the app factory; see `docs/FEATURE_INVENTORY.md`.
4. **No `requirements.txt`.** `docs/quickstart.md` still references one; the
   project uses `pyproject.toml` + `uv.lock`.
5. **Large generated docs tree.** The 80k-file `docs/` count is dominated by
   generated spec/FR/NFR stubs. Prefer the maintained entry points above.

## Contributing

1. Branch from `main` (`feature/...`, `fix/...`).
2. Keep changes scoped; add tests.
3. Run the gates: `just test` and `just lint` for Rust, `uv run poe all` for
   Python.
4. Add an ADR under `docs/adr/` (MADR format) for any non-trivial decision, and
   a spec under `docs/specs/` for any new endpoint or pipeline.
5. Do not break the public surface (`/health`, `/evidence`, `/api/v1/*`); if
   the shape changes, version it under `/api/v2/...`.
6. Open a PR using `.github/pull_request_template.md`.

See [`AGENTS.md`](AGENTS.md) for the full repo-level rules (env prefix,
process-safety hooks, workspace/justfile coupling).

## License

MIT © 2026 Koosha Pari. See [`LICENSE`](LICENSE).

---

### Proposed GitHub description

> Agent-native requirements traceability and project management: a claims-graph
> service exposing coverage, impact, confidence, and spec-drift analysis over
> HTTP, MCP, and CLI.

*(Not applied — proposed only.)*
