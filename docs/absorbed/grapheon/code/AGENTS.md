# AGENTS.md — Grapheon

> Repo-level instruction file for any AI agent (Codex, Claude, etc.) working in this directory.

## What this is
Grapheon is a claims-graph store + service. The original name was **Tracera** (renamed to Grapheon on 2026-07-14). The Grapheon server exposes AI-DD endpoints (`/api/v1/coverage-matrix`, `/api/v1/impact`, `/api/v1/confidence`, `/api/v1/governance/spec-check`, `/api/v1/blast-radius`, `/api/v1/trace/forward|reverse/:id`) plus `/health`, `/evidence`, `/sdlc-pm/*`, `/org-intel/*`.

## Working directory
`/Users/<REDACTED>/CodeProjects/Phenotype/repos/Grapheon` (was `Tracera/`)

## Hard rules
1. **Don't kill processes by name without going through the Process-Safety hooks** — see `~/.local/bin/{kill,pkill,killall}` wrappers + `~/.claude/settings.json` + `~/.codex/config.toml`. Override: `SAFEKILL_OVERRIDE=1 SAFEKILL_CONFIRM=i-know-what-i-am-doing`.
2. **All env vars use the `GRAPHEON_` prefix** — `GRAPHEON_BIND_ADDR`, `GRAPHEON_API_URL`, `GRAPHEON_DB`, `GRAPHEON_LOGS`, `GRAPHEON_PORT`, `GRAPHEON_HOST`, `GRAPHEON_USER`, `GRAPHEON_PASS`, `GRAPHEON_DATA`, `GRAPHEON_TOKEN`, `GRAPHEON_KEY`. The legacy `TRACERA_*` aliases are honored for back-compat but should not be used in new code.
3. **Don't break the API contract** — `/health`, `/evidence`, `/api/v1/*` paths are part of the public surface. If you change shape, version it (`/api/v2/...`).
4. **Don't commit secrets.** Use env vars. The launchd plist has a `EnvironmentVariables` block — that's the only place.
5. **Don't move crates around** without updating the workspace `Cargo.toml` AND the `justfile` workspace recipes.
6. **Don't edit `Tracera/`** — that directory no longer exists. The rename is permanent.

## Workflow rules
- Use the canonical task runner: `just` (preferred), `task` (polyglot fallback), `make` (back-compat shim).
- Run `just test` before pushing — it must pass.
- ADRs in `docs/adr/` MUST be added for any non-trivial decision. Use the MADR template (Context / Decision / Consequences / Alternatives).
- Specs in `docs/specs/` for any new endpoint or pipeline.

## Common tasks
| Task | Recipe |
|---|---|
| Build all crates | `just build-all` |
| Run dev | `just dev` |
| Build + deploy | `just deploy` |
| Restart service | `just restart` |
| Tail logs | `just live-log` |
| Run tests | `just test` |
| Lint | `just lint` |

## Cross-project consumption
- `thegent/benchmark/forge_eval/ai_dd/claims_graph.py` writes to `GRAPHEON_API_URL` (the AI-DD mirror)
- `grapheon-frontend/apps/web/src/lib/api.js` reads from the `/api/v1/*` endpoints
- `grapheon-bindings/go/client/client.go` is a Go client library
- See `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` and `../PHENOTYPE_GOVERNANCE.md` for the cross-project scorecard

## Compliance
- This repo is part of the Phenotype governance program. See `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` (compliance score: 95%) and `../PHENOTYPE_GOVERNANCE.md` (cross-project contract).
- Soft-goal status (SG-A through SG-L): see `SG_A_THROUGH_L.md` for trigger conditions and activation instructions.
