# Absorption manifest: `KooshaPari/zz-archive-grapheon` -> Tracera

- **Status**: absorbed (all refs preserved + content extracted)
- **Date**: 2026-11-30
- **Lane**: ABSORB ARC 2026-11-30 / `grapheon`
- **Destination branch**: `absorb/grapheon`
- **Source repo**: `https://github.com/KooshaPari/zz-archive-grapheon` (private, archived)
- **Host that served the work**: `[mac]` (git-only operations; no build/compile run)

## 1. Why this repo was absorbed

Grapheon is the predecessor service of Tracera: Rust `crates/` workspace + Python `alembic`
migrations + TypeScript frontend + 80k generated docs. Tracera superseded it, so the repo was
archived (`zz-archive-grapheon`). The archive is now folded into Tracera so Tracera is the single
remaining holder of the code, and the archive repo can be deleted.

## 2. Refs preserved (lossless)

All 10 remote refs were mirrored, fetched into Tracera and pushed to `origin` under
`refs/absorbed/grapheon/*`. Nothing was rewritten or squashed; every original commit is reachable.

| Original ref | SHA | Present in Tracera |
|---|---|---|
| `HEAD` (-> main) | `157b417d3290122b1c899f211e62e491eaced9c7` | yes |
| `refs/heads/main` | `157b417d3290122b1c899f211e62e491eaced9c7` | yes |
| `refs/heads/fix/nightly-smoke-test-database-url` | `486724859688c9aee3df85f07ed1d7e2cd0aadfa` | yes |
| `refs/heads/fix/owner-auto-merge-20260901-grapheon` | `80bb2cb5b87f88598fc8da544d5781f4354d742a` | yes |
| `refs/heads/fix/trunk-jq-20260902` | `2d57f47ac870aa629234ac2293a123976a71c746` | yes |
| `refs/heads/preserve/grapheon/20260901/artifact/preserve-record-19fe36e` | `486724859688c9aee3df85f07ed1d7e2cd0aadfa` | yes |
| `refs/heads/preserve/grapheon/20260901/payload/alembic-4e649abf` | `c9fe182c8174755b656ad74ff327ac006978fdc4` | yes |
| `refs/heads/preserve/grapheon/20260901/payload/crates-0019b74b` | `c9fe182c8174755b656ad74ff327ac006978fdc4` | yes |
| `refs/heads/preserve/grapheon/20260901/payload/frontend-6cecc4a4` | `c9fe182c8174755b656ad74ff327ac006978fdc4` | yes |
| `refs/heads/preserve/grapheon/20260901/payload/src-be5418da` | `c9fe182c8174755b656ad74ff327ac006978fdc4` | yes |
| `refs/heads/security/quinn-proto-0.11.19-rustls-0.23.45` | `81661cd431c9abd2f6b6de284a97e583d73f86d4` | yes |

Verification: `git cat-file -e <sha>` for every SHA above -> **0 misses**.

Short-SHA notes: the five `preserve/grapheon/20260901/*` refs were the pre-archive payload
snapshots (alembic, crates, frontend, src) plus the artifact `preserve-record`; all four payload
refs resolve to the same commit `c9fe182c`, i.e. the payload was captured as one tree.

Also recorded: **no stashes** (`git stash list` in the bare mirror -> work-tree operation, N/A for
a mirror; the archive carried no local work tree) and **no dangling commits** (`git fsck
--lost-found` -> empty output).

## 3. Gem sweep: what existed in Grapheon and not in Tracera

Measured at Grapheon `main` `157b417d` vs Tracera `main`:

- Grapheon tree: **80,534 paths**
- Tracera tree: **2,592 paths**
- Grapheon-only: **80,385 paths**
- of which **80,343 are under `docs/`** and **191 are everything else**

### 3.1 Docs (80,343)

80,343 - 615 genuine = **79,728 machine-generated placeholder docs** (hex-suffixed filenames,
e.g. `0200-grpc-for-internal-services-3644a684.md`, produced by a doc-farm run). They are preserved
verbatim in the absorbed refs; they are **not** copied into the worktree because they contain no
information beyond their titles.

Retained genuine docs: **615** files under `docs/absorbed/grapheon/docs/`, including:
`adrs/` 150 (+1 ADR unique to a non-main branch, below), `fr/` 101, `nfr/` 101, `specs/` 100,
`graph/` 37, `runbooks/` 30, `tutorials/` 29, `wiki/` 26, `adr/` 7, plus `audit/`, `ops/`,
`security/`, `harmonization/`, `user-journeys.md`, `FEATURE_INVENTORY.md`,
`functional_requirements.md`.

### 3.2 Branch-unique content

Path-by-path comparison of all 10 refs against `main` found **exactly one** path that exists on no
other ref:

- `docs/adrs/0044-database-naming-grapheon_<purpose>.md` (blob `b19af48e`, identical on all 9
  non-main refs). The `<`/`>` characters make it un-checkoutable on Windows and it is absent from
  `main`, so it would have been lost on a naive main-only absorb. Captured at
  `docs/absorbed/grapheon/docs/adrs/0044-database-naming-grapheon_purpose.md`.

### 3.3 Code (191 non-docs paths, 21.2 MB)

Packed **159 of 191** paths into `docs/absorbed/grapheon/code.tar.gz` (212,480 bytes gzipped,
sha256 `f0b7c4642738fac245a3c0ab65fc13e60f020947745d2b6a1ababd4f553f2380`), at original paths, with
`code/INDEX.tsv` carrying `sha256`, bytes and path for every member.

Why packed, not checked out: the payload is a near-copy of Tracera's own `crates/`, `src/` and
`frontend/`. Checked out as live source it put SonarCloud **new-code duplication at 26.3%** (gate
<= 3%) and pulled 44k predecessor lines into CodeQL/Trunk scope. As a single archive the content is
still byte-verified (INDEX.tsv) and diffable, without pretending to be live source. The 32 excluded
paths and why:

| Excluded | Reason |
|---|---|
| `.runtime/Data-grapheon/grapheon/grapheon-server` (19.6 MB) | compiled binary artifact, not source; reproducible from `crates/` |
| `.runtime/Data-grapheon/grapheon/grapheon.db` | runtime SQLite data file |
| `Cargo.lock`, `uv.lock`, `frontend/bun.lock` | lockfiles: regenerated, not modules |
| `*.log`, `push_v*.log`, `pr_out.log`, `verify_*.txt`, `*_out.txt`, `*_err.txt`, `t1.txt`, `t1e.txt`, `uv_script_*.txt`, `openapi_*.txt`, `checkout.log` | transient command output captured into the tree by an earlier agent |

Genuine code recovered (worth-keeping list):

| Grapheon path | What it is | Tracera state at absorb time |
|---|---|---|
| `crates/grapheon-nats/` (`Cargo.toml`, `src/lib.rs` ~2.3 KB) | NATS event-bus integration crate | no NATS crate; Tracera has `queue/` (see below) |
| `crates/grapheon-minio/` | MinIO/S3 object-store crate | no equivalent |
| `crates/grapheon-neo4j/` | Neo4j graph client | Tracera has `tracera-neo4j` (crate); ref kept for comparison |
| `crates/grapheon-server/src/cost_tracking.rs` | per-request cost accounting | no equivalent in Tracera |
| `crates/grapheon-server/src/otel.rs` | OpenTelemetry wiring | Tracera has `tracera-server/src/observability.rs` (compare) |
| `crates/grapheon-server/src/metrics.rs` | Prometheus metric set | Tracera `routes/metrics.rs` is a stub; this is the fuller implementation |
| `crates/grapheon-server/src/queue/mod.rs` | queue abstraction | Tracera `queue/` exists; ref kept |
| `crates/tracera-server/src/{ingest,pg_store,sqlite_store}.rs` | predecessor of Tracera's own server modules | Tracera has its own; kept under `code/legacy/` for divergence review |
| `crates/tracera-edge/src/lib.rs` | edge layer | Tracera has its own |
| `fuzz/fuzz_targets/ingest_fuzz.rs` | ingest fuzzing target | Tracera has no fuzz target |
| `tests/test_smoke.py` | Python smoke test | Tracera has its own suite; kept for coverage gap review |
| `packaging/` (`launch-tracera.ps1`, `tracera.ico`) | Windows launcher + icon | not in Tracera |
| `alembic/`, `alembic.ini`, `.sqlx/`, `.github/`, `.circleci/`, `deploy/`, `.deploy/`, `frontend/` | full project skeleton incl. CI, migrations, frontend | Tracera has newer equivalents |
| `HANDOFF-tracera-merge.md`, `WBS.md`, `SG_A_THROUGH_L.md`, `preserve/` | migration handoff and preserve records | no equivalent; kept |

### 3.4 Registry-side artifacts absorbed

`docs/absorbed/grapheon/registry/`:

- `projects/Grapheon.json`, `projects/grapheon-bindings.json` - project registry entries
  (`gh_url`, `remote_head_sha`, workspace members).
- `audits/grapheon-live-reconciliation-20260905.md` - live reconciliation audit.
- `audits/grapheon-tracera-consumer-audit-20260904.md` - Tracera consumer audit.
- `audits/grapheon-preservation-bundle-manifest-20260904.json` - the prior preservation bundle
  manifest (this is the second absorb of Grapheon; the 2026-09-04 preservation captured
  `8b57aa38`, and the archive's `main` had since moved to `157b417d`).

## 4. Related repos

- `KooshaPari/grapheon-bindings` **no longer exists** on GitHub (GraphQL: `Could not resolve to a
  Repository`). Its absorption record states the content was merged into `phenotype-go-sdk` at
  `packages/graphclient/`. No local clone of `phenotype-go-sdk` was present on this host at absorb
  time, so that claim is **unverified** (not contradicted).
- A stale launchd job `com.phenotype.grapheon.plist` points at
  `Phenotype/Data/grapheon/grapheon-server`, which no longer exists. The plists survive only as
  disabled backups in `host-ops/.backups/launchagents-20261110/` and
  `host-ops/.disabled-20261110/`.

## 5. Verification performed

| Check | Result |
|---|---|
| `git ls-remote` source ref count | 11 lines (HEAD + 10 branch refs) |
| `git clone --mirror` ref count | 10 refs |
| every source SHA present in Tracera (`git cat-file -e`) | 0 misses |
| `refs/absorbed/grapheon/*` on `origin` | 10 refs, SHAs match source exactly |
| unique paths per non-main ref vs `main` | 1 (captured) |
| `git fsck --lost-found` on mirror | empty (no dangling objects) |
| worktree content committed | `docs/absorbed/grapheon/{docs,code.tar.gz,code/INDEX.tsv,registry}` + manifest |
| tarball integrity | `code/INDEX.tsv` sha256 per member; 159 members |

## 6. Deletion gate

`KooshaPari/zz-archive-grapheon` may be deleted **only after** this PR is merged and the off-machine
bundle is verified. Bundle path and verification result are recorded in the lane report
(`~/CodeProjects/temp/absorb-arc-20261130/reports/grapheon.md`).
