# Grapheon (absorbed)

Grapheon is Tracera's predecessor service. The `KooshaPari/zz-archive-grapheon` repository was
absorbed here on 2026-11-30; the archive repo can be deleted once
`docs/absorption/migrated-from-grapheon-archive/ABSORPTION.md` records the bundle gate as passed.

## Layout

| Path | Contents |
|---|---|
| `code.tar.gz` | 159 real files from Grapheon `main` at original paths (Rust crates, alembic migrations, frontend, CI, packaging, handoff docs). Compiled binaries, lockfiles and agent log litter excluded. Packed rather than checked out so the predecessor's near-duplicate source does not enter Sonar/CodeQL analysis scope. |
| `code/INDEX.tsv` | `sha256`, byte size and path for every file in `code.tar.gz`, so the archive can be regenerated and its contents verified without extracting. |
| `docs/` | 616 genuine documents (ADRs, FR/NFR, specs, graph design, runbooks, tutorials, wiki, audits, security, ops) from Grapheon `main`, plus ADR-0044 which existed only on non-main branches. Duplicates intentionally kept though Tracera has its own copies. |
| `registry/` | Project registry entries (`projects/`) and prior absorb audits + preservation bundle manifest (`audits/`) that lived outside the archive repo. |

## Full history

Every Grapheon commit is reachable from `refs/absorbed/grapheon/heads/*` on `origin`, including the
four `preserve/grapheon/20260901/payload/*` snapshot branches. Nothing was squashed or rewritten.
To inspect a historic tree:

```bash
git fetch origin 'refs/absorbed/grapheon/*:refs/absorbed/grapheon/*'
git log --oneline origin/refs/absorbed/grapheon/heads/main | head
git show origin/refs/absorbed/grapheon/heads/main:.runtime/Data-grapheon/  # still fully present in history
```

The 79,728 machine-generated placeholder docs under `docs/` are deliberately not checked out here;
they remain retrievable from those refs. Do not re-add them.

The predecessor source is shipped as `code.tar.gz` for the same reason plus one more: it is a
near-copy of Tracera's own `crates/`, `src/` and `frontend/`, and checking it out as live source
pushed SonarCloud new-code duplication to 26.3% (gate: <= 3%). To extract:

```bash
cd docs/absorbed/grapheon && mkdir -p /tmp/gr-code && tar -xzf code.tar.gz -C /tmp/gr-code
shasum -a 256 -c <(awk -F'\t' 'NR>1 {print $1"  "$3}' code/INDEX.tsv)  # run from /tmp/gr-code
```

## Not absorbed here

- The 19.6 MB compiled `grapheon-server` binary and its `.db` from `.runtime/` (reproducible from
  `crates/`; still in history).
- `KooshaPari/grapheon-bindings` no longer exists; its content reportedly lives in
  `phenotype-go-sdk` at `packages/graphclient/` (unverified on this host).
