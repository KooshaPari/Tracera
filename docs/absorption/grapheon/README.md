# Grapheon absorption record

Source repository: `KooshaPari/zz-archive-grapheon` (archived; original name `Grapheon`).
Absorbed 2026-11-30 by the absorb arc (lane: grapheon).

Source refs preserved on this repository as `refs/heads/preserve/grapheon-20260901/*`:

| Ref                                                        | Tip                                         |
| ---------------------------------------------------------- | ------------------------------------------- |
| `main`                                                     | `157b417d3`                                 |
| `fix/nightly-smoke-test-database-url`                      | `486724859`                                 |
| `fix/owner-auto-merge-20260901-grapheon`                   | `80bb2cb5b`                                 |
| `fix/trunk-jq-20260902`                                    | `2d57f47ac`                                 |
| `security/quinn-proto-0.11.19-rustls-0.23.45`              | merged into Tracera history before this arc |
| `preserve/grapheon/20260901/{artifact,payload}/*` (6 refs) | ingested payload snapshots                  |

Off-machine all-refs bundle: `grapheon-20261129.bundle`,
sha256 `12e59f9922de28d5e6bc374978182493e6386f0f2dd1d87d79e73ab4cda5ca10`, 436,916,970 bytes,
stored on iCloud Drive at `off-machine-bundles/20261129/`.

## What was absorbed, and from which ref

Absorbed byte-identically from the source tree at ingest; the source ref is `main` unless
stated. The 22 Markdown files under `docs/` were afterwards reformatted by Prettier 3.6.2
(the formatter CI runs) in `d3f93dc8d`, so those files differ from the source in whitespace
and layout only - no absorption content changed, and the byte-identity claim no longer holds
for them. `HANDOFF-tracera-merge.md` and `open-work-report.md` are among the reformatted
files.

| Destination                                                                     | Source path                                      | Why kept                                                                                                                                          |
| ------------------------------------------------------------------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `docs/adr/0001-0004`, `AUTO_UPDATE.md`, `CODE_SIGNING.md`, `MOBILE_STRATEGY.md` | `docs/adr/*`                                     | Tracera has no `docs/adr`; these four ADRs plus three mobile/signing/update strategy notes are the only hand-written decision records in Grapheon |
| `docs/audit/AUDIT_part1.md`, `part2.md`                                         | `docs/audit/*`                                   | 46 KB two-part product audit; Tracera `docs/audit` holds newer receipts but not this narrative                                                    |
| `docs/functional_requirements.md`, `docs/user-journeys.md`                      | same                                             | Requirement and journey baselines not present in Tracera docs                                                                                     |
| `docs/observability/ALERTING.md`, `OBSERVABILITY_ROADMAP.md`                    | same                                             | Tracera has `OTEL-SPEC.md` only; alerting policy and roadmap are additive                                                                         |
| `docs/ops/ROLLBACK.md`                                                          | same                                             | Rollback runbook; Tracera `docs/ops` holds only `TRACEABILITY.json`                                                                               |
| `docs/security/THREAT_MODEL.md`                                                 | same                                             | Threat model; no equivalent under Tracera `docs/security`                                                                                         |
| `docs/visual/PROVENANCE.md`, `motion.md`, `typography.md`                       | same                                             | Design-system notes; Tracera has no `docs/visual`                                                                                                 |
| `clippy.toml`                                                                   | `clippy.toml`                                    | Carried in verbatim, then removed; see exclusions                                                                                                 |
| `.github/workflows/python-dependency-integrity.yml`                             | same                                             | Carried in verbatim, then removed; see exclusions                                                                                                 |
| `docs/absorption/grapheon/HANDOFF-tracera-merge.md`                             | root                                             | Records why the 2026-07 Tracera/Grapheon merge diverged and was abandoned; needed context for this absorption                                     |
| `docs/absorption/grapheon/SG_A_THROUGH_L.md`                                    | root                                             | Soft-goal implementation record (WebGL/graph work)                                                                                                |
| `docs/absorption/grapheon/open-work-report.md`                                  | `preserve/grapheon/20260901/open-work-report.md` | Archive-time work state: 0 open issues                                                                                                            |

## Code kept as reference, not built

`docs/absorption/grapheon/code/` holds code that has no landed Tracera equivalent but is not
wired into the workspace (so it cannot break the build). Port them deliberately, not by copy:

| File                        | Source                                        | Status in Tracera                                                                                   |
| --------------------------- | --------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `cost_tracking.rs`          | `crates/grapheon-server/src/cost_tracking.rs` | no equivalent anywhere in Tracera                                                                   |
| `metrics.rs`                | `crates/grapheon-server/src/metrics.rs`       | Tracera has `routes/metrics.rs` only                                                                |
| `otel.rs`                   | `crates/grapheon-server/src/otel.rs`          | Tracera `crates/tracera-server/src/observability.rs` is a 754-byte stub; this is the 5.3 KB version |
| `ingest_fuzz.rs`            | `crates/grapheon-server/fuzz/fuzz_targets/`   | Tracera `fuzz/` has six targets, none for ingest                                                    |
| `grapheon-nats-*`           | `crates/grapheon-nats/`                       | no NATS crate in Tracera; `tracera-events` covers part of the surface                               |
| `grapheon-minio-Cargo.toml` | `crates/grapheon-minio/`                      | no MinIO crate in Tracera                                                                           |
| `grapheon-neo4j-Cargo.toml` | `crates/grapheon-neo4j/`                      | superseded by `crates/tracera-neo4j`                                                                |

## Deliberately not absorbed

| Excluded                                                                                                                                                      | Reason                                                                                                                                                                          |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `docs/adrs/` (10,274 files), `docs/fr/`, `docs/nfr/`, `docs/wiki/`, `docs/tutorials/`, `docs/specs/`, `docs/runbooks/`, `docs/graph/` (80,534 files, ~700 MB) | Machine-generated filler: `docs/adrs` alone is 10,272 pseudo-ADRs named `<n>-<random-slug>.md`; `docs/wiki` is hashed filenames (`wiki-00003e3b.md`). No human-authored content |
| `crates/tracera-server/src/{ingest,pg_store,sqlite_store}.rs`                                                                                                 | Single-file ancestors of Tracera's current `ingest/`, `pg_store/`, `sqlite_store/` module trees; absorbing would regress a refactor                                             |
| `crates/grapheon-server/src/queue/mod.rs`                                                                                                                     | Ancestor of Tracera's 11-file `queue/` module                                                                                                                                   |
| `frontend/apps/web/src/*`                                                                                                                                     | Prototype React app; Tracera's `frontend/apps/web` is a full application with Storybook, e2e and a11y suites                                                                    |
| `AGENTS.md`                                                                                                                                                   | Describes Grapheon-as-renamed-Tracera, `GRAPHEON_*` env vars, and "don't edit Tracera" - actively wrong in this repository                                                      |
| `Justfile`                                                                                                                                                    | Grapheon-specific launchd/deploy recipes; Tracera uses `Makefile` + `Taskfile.yml`                                                                                              |
| `pytest.ini`, `tests/test_smoke.py`                                                                                                                           | Placeholder tests (`assert 1 + 1 == 2`); `pytest.ini` would also re-scope Tracera's `tests/` tree, which is `.cjs`-based                                                        |
| `.runtime/Data-grapheon/*`                                                                                                                                    | Runtime database artifacts, not source                                                                                                                                          |
| `*.log`, `*_out.txt`, `*_err.txt`, `t1*.txt`, `push_via_api.py`, `debug_gh.py`, `_run_push.cmd`                                                               | Agent scratch output from the archive push                                                                                                                                      |
| `clippy.toml`                                                                                                                                                 | Absorbed verbatim, then removed in `d3f93dc8d`: the root clippy config is foreign to Tracera and its typo'd `single-char-binding-name-threshold` is an unknown field clippy rejects as a hard error (exit 101), reddening Rust lint. Removed file was blob-identical to the archive copy, so removal is lossless |
| `.github/workflows/python-dependency-integrity.yml`                                                                                                            | Absorbed verbatim, then removed in `d3f93dc8d`: its final step imports `mcp`, which is not a Tracera dependency, so the lock check fails deterministically. Removed file was blob-identical to the archive copy                                      |
