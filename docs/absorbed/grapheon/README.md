# Grapheon (absorbed)

Grapheon is Tracera's predecessor service. The `KooshaPari/zz-archive-grapheon` repository was
absorbed here on 2026-11-30. Its real source is checked in at original paths under `code/`, so the
content is reachable from Tracera's main line as ordinary files rather than a bundle. The archive
repo can be deleted once this lands.

## Layout

| Path | Contents |
|---|---|
| `code/` | 154 real files from Grapheon `main` at their original paths (Rust crates, alembic migrations, frontend, CI, packaging, handoff docs). Compiled binaries, lockfiles and agent-log litter were excluded. Plain files, not an archive. |
| `code/INDEX.tsv` | `sha256`, byte size and path for every file under `code/`, so any file can be verified in place. |
| `docs/` | 616 genuine documents (ADRs, FR/NFR, specs, graph design, runbooks, tutorials, wiki, audits, security, ops) from Grapheon `main`, plus ADR-0044 which existed only on non-main branches. |
| `registry/` | Project registry entries (`projects/`) and prior absorb audits + preservation bundle manifest (`audits/`) that lived outside the archive repo. |

## Why `code/` is excluded from analyzers

The predecessor source is a near-copy of Tracera's own `crates/`, `src/` and `frontend/`. On
2026-11-30 a trial checkout as live source pushed SonarCloud new-code duplication to 26.3% (gate
<= 3%) and tripped lint/format drift across five languages. It is absorbed reference material, not
maintained source, so `docs/absorbed/` is excluded from Sonar (analysis + CPD), `ruff`, `mypy`,
Trunk and the local pre-commit hooks, exactly like `docs/state/`. Integrity is enforced by
`code/INDEX.tsv`.

## Verify a file in place

```bash
cd docs/absorbed/grapheon/code
shasum -a 256 -c <(awk -F'\t' 'NR>1 {print $1"  "$3}' INDEX.tsv)
```

## Full history

Every Grapheon commit is reachable from `refs/absorbed/grapheon/heads/*` on `origin`, including the
four `preserve/grapheon/20260901/payload/*` snapshot branches. Nothing was squashed or rewritten.

```bash
git fetch origin 'refs/absorbed/grapheon/*:refs/absorbed/grapheon/*'
git log --oneline origin/refs/absorbed/grapheon/heads/main | head
git show origin/refs/absorbed/grapheon/heads/main:.runtime/Data-grapheon/  # still fully present in history
```

The ~79,700 machine-generated placeholder docs under Grapheon `docs/` are deliberately not checked
out here (they are 244 MB of synthetic ADR/spec/FR/NFR/tutorial/runbook/wiki/graph boilerplate);
they remain retrievable from those refs. The 616 `docs/` files kept here are the genuine subset.

## Not absorbed here

- The 19.6 MB compiled `grapheon-server` binary and its `.db` from `.runtime/` (reproducible from
  `crates/`; still in history).
- `KooshaPari/grapheon-bindings` no longer exists; its content reportedly lives in
  `phenotype-go-sdk` at `packages/graphclient/` (unverified on this host).
