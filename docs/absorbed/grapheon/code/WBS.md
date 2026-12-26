# WBS — Grapheon (2026-08-09)

**Repo:** Grapheon / Tracertm
**Status:** initial skeleton; expand as scope grows.
**Owner:** forge (agent CLI). **Driver:** `proc` / `proc <id>`.

## Phase overview

| Phase | Tasks | Theme | Outcome |
|-------|-------|-------|---------|
| 0 | 1–5 | audit close-out + inventory | reproducible baseline |
| 1 | 6–15 | Python (`tracertm`) docstring coverage | ≥80% public-API docstring |
| 2 | 16–25 | Rust service type-stubs + bindings | shared types stable |
| 3 | 26–35 | MCP integration hardening | MCP tools verified |
| 4 | 36–50 | test coverage expansion (Python + Rust) | ≥70% line coverage |
| 5 | 51–60 | CI hardening (ruff + mypy + bandit + clippy) | 0 findings |
| 6 | 61–70 | release hygiene (uv.lock sync) | tagged releases |
| 7 | 71–80 | integrate & ship | `grapheon-v0.x` tag |

---

## Phase 0 — Audit (tasks 1–5)

| ID | Title | depends_on | ac |
|----|-------|------------|----|
| 1 | inventory modules in `tracertm/` + Rust crates | — | ac_v1 |
| 2 | scan remaining mypy errors (Python side) | 1 | ac_v1 |
| 3 | scan clippy warnings (Rust side) | 1 | ac_v1 |
| 4 | scan bandit MEDIUM findings (Python side) | 1 | ac_v1 |
| 5 | tag current HEAD as `grapheon-v0.x` baseline | 1–4 | ac_v1 |

---

## Ac conventions

- `ac_v1`: commit on `main` with conventional subject + DAG id in footer.
- `ac_test`: `pytest -q tests/` (Python) + `cargo test` (Rust) exit 0.
- `ac_clippy`: `cargo clippy -- -D warnings` exits 0.

---

## Notes

- Part of the **Phenotype Fleet** (cross-repo audit at
  `pheno-harness/_cockpit/XREPO_BACKLOG.json`).
- Python deps must remain synchronized with `uv.lock`.
- AMC / Agentora remains paused per `pheno-harness/AGENTS.md §3.2`.
- Branch taxonomy: 8-prefix (feat/, fix/, chore/, docs/, test/, refactor/,
  perf/, build/).
