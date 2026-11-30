# Grapheon — `feat/tracera-persistent-trace-repository` merge handoff

**Repo:** `<REDACTED>/Grapheon`
**Generated:** 2026-07-26 (machine-forge)
**Status:** UNRESOLVED — requires a human-gated **one-time** `--allow-unrelated-histories`
merge. This document is the executable cheat-sheet.

> **2026-07-25 update (machine-forge):** Strategy 4a executed as a smoke test in
> `merge/tracera-into-airlock`, then aborted. **The divergence is deeper than
> file-level conflict**: the tracera branch's `Cargo.toml` declares
> `repository = "https://github.com/KooshaPari/Tracera"` and a Tracera root
> package. The branch is a wholesale rename of a separate Tracera repo into
> the Grapheon tree, not a Grapheon branch. A file-level merge produces a
> tree that is not Grapheon. **The correct resolution is option (a) below**:
> extract the persistence work into a substrait of small, PR-scoped cherry-picks
> landing directly into `airlock-recovery`, not a merge of the whole branch.
> The pre-tracera-merge safety tag at `a1e22449a` is preserved regardless.

---

## 1. Why this branch is special

`feat/tracera-persistent-trace-repository` is **not a descendant of the
current Grapheon HEAD**. It was forked from a different base and developed
in parallel; the two histories share zero commits.

| ref                                                      | HEAD sha    | height      | description                                                                                                                                  |
| -------------------------------------------------------- | ----------- | ----------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `airlock-recovery/wip/2026-07-15-recovered-545e737-main` | `a1e22449a` | 3 commits   | Canonical airlock-recovery main post Graphite-wave4 recovery                                                                                 |
| `feat/tracera-persistent-trace-repository`               | `e1f905693` | 597 commits | Persistent trace repo work — full Tracera stack (axum server, tracera-edge Worker, MCP, audit, alembic) — diverged from a different ancestry |

Confirmed by `git merge-base airlock-recovery/...-main feat/tracera-...`
returning **empty** (no shared ancestor).

Top-of-tracera commit chain (newest first):

```
e1f905693 fix(tracera): enforce persistent audit invariants
3d01706a8 feat(tracera): persist evidence traces and audits
d5c072394 build: add canonical Grapheon lockfile
9c80d6c8c chore(wip): preserve pre-reconcile canonical dirty tree 2026-07-03
a9ef47b13 fix(workspace): use tracera edge crate
1cf3609c6 fix(deploy): wrangler API origin -> pheno.studio (#684)
86f8c861f feat(release): cargo-dist config (#683)
8aab1da8b feat(edge): tracera-edge Worker (rebased) (#680)
f54c09615 feat(mcp): native Rust tracertm-mcp (rebased) (#678)
06ac3b9df feat(server): native tracera-server axum crate, 20 endpoints (rebased) (#677)
ea6f4ac05 chore: gitignore bloat guard (electron app-builder-bin + caches) (#676)
5a081e307 chore(cleanup): remove archived agileplus specs, claude commands, dispatch-mcp, mcp-tool-chest, Tracertm-rs
d54153161 chore(tier-0): identity re-classify (RTM/PM) + L7-010 taxonomy rerender + dispatch-mcp ADR-071/072 + WORKLOG meta-bundle (#664)
82a8860aa docs: recover regressed Tracera docs (since Dec 2025) (#666)
3d87a003e fix: Tracera deploy unblock (Dockerfile + alembic + route parity) (#665)
9c489aaa4 harmonize: Tracera vs AgilePlus PM ideology diff + embed-architecture (#662)
631109f57 fix: wire missing Tracera routers (endpoint parity vs oracle) (#661)
262399620 fix: restore account_repository to repair FastAPI import regression (#660)
38b2d218e audit: Tracera deep audit — part2 (G-Observability H-Performance I-Data J-Docs/DX K-Ops/Deploy L-Governance/Traceability) (#656)
c42589406 audit: Tracera part1 (A-Architecture B-Domain/Types C-API D-Testing E-CICD F-Security) (#655)
```

The diff against airlock-recovery main is enormous (`80,529 files changed, 2,683 insertions, 4,419,707 deletions`) — the tracera branch is a **stripped-down fork** that has deleted the deploy/CI/Python-frontend surface and replaced it with the Tracera edge crate + server stack.

---

## 2. What we know about the merge shape

- **Topology:** two-parent merge with **no shared ancestor**. Git will refuse
  a normal `git merge`; you must pass `--allow-unrelated-histories`.
- **Blast radius:** the diff appears to be additive from the tracera side
  (added crates + scripts + docs) but the airlock-recovery branch retains
  `.deploy/`, `.github/`, `alembic/`, `frontend/`, `sqlx/`, `Cargo.lock`
  rerolls, and `Runbook` content. A merge will produce a **highly
  conflicted** tree that cannot be machine-resolved.
- **Likely intent:** the tracera branch is being treated as a **fresh
  offshoot** that should land on top of (or alongside) the airlock-recovery
  branch via a `git read-tree -m` style operation, not via a textual
  three-way merge. The 597 commits and 4.4M deletions strongly suggest
  the operator intends to **replace** portions of the airlock-recovery
  tree (likely `crates/`, `frontend/`, `docs/`) with the tracera variant
  while keeping the airlock-recovery `.deploy/`, `.github/`, and CI
  surface intact.

---

## 3. Pre-merge checklist

- [ ] Confirm `airlock-recovery/wip/2026-07-15-recovered-545e737-main` is
      the desired destination ref for the new history. If the operator
      prefers `main` (currently nonexistent on the remote), create it
      first: `git branch main a1e22449a` and `git push origin main`.
- [ ] Confirm no in-progress feature branches are mid-merge on the
      tracera side (`git branch -r | grep tracera`).
- [ ] Confirm the tracera branch has been CI-green on its own (it
      carries PRs #654–#684 in its log — check the most recent GitHub
      Actions run on `feat/tracera-persistent-trace-repository`).
- [ ] Schedule a **maintenance window**: the merge will rewrite a large
      portion of the tree and a force-push will be required.

---

## 4. The merge procedure (human-gated)

> **Historical (superseded).** This section records the 2026-07 whole-branch merge attempt, which
> diverged and was abandoned; the current path is the per-path absorption recorded in
> [`README.md`](./README.md). None of 4a-4c is an operating procedure: 4a was the recommended
> branch-merge path at the time, and 4b/4c are alternatives that were considered and not taken.
> They are kept only as context for why the branch merge failed.

### 4a. Historical: merge branch with a marker commit (superseded, not recommended)

```bash
# 0. Safety net.  Tag the current airlock-recovery HEAD so we can
#    recover trivially if the merge goes wrong.
git tag pre-tracera-merge a1e22449a

# 1. Create the merge branch off the airlock-recovery HEAD.
git checkout -b merge/tracera-into-airlock a1e22449a

# 2. Pull the tracera branch as a fetch-only ref (in case it isn't local).
git fetch origin feat/tracera-persistent-trace-repository

# 3. The actual merge. --allow-unrelated-histories is mandatory because
#    git merge-base returns empty.  -s ours is a SAFE strategy: it
#    declares "the airlock-recovery tree wins every conflict" so the
#    merge always succeeds, then we use `git read-tree` in step 4 to
#    cherry-pick the tracera paths we actually want.
git merge --allow-unrelated-histories -s ours \
    --no-commit feat/tracera-persistent-trace-repository

# 4. Cherry-pick the tracera paths we want to bring across.  DO NOT use
#    `git checkout feat/tracera -- .` blindly — that will overwrite the
#    airlock-recovery .deploy/ / .github/ / alembic surface.  Instead,
#    surgically `git checkout` only the tracera-unique paths.
git checkout feat/tracera-persistent-trace-repository -- \
    crates/tracera/ \
    crates/tracera-server/ \
    crates/tracera-edge/ \
    crates/tracertm-mcp/ \
    scripts/tracera/ \
    docs/tracera/ \
    Cargo.toml \
    Cargo.lock \
    wrangler.toml

# 5. Stage, commit, and push.
git add -A
git commit -m "merge(tracera): onboard persistent-trace-repository branch

Cherry-picked the tracera crate surface (tracera, tracera-server,
tracera-edge, tracertm-mcp) and supporting docs onto the
airlock-recovery canonical tree.  Kept airlock-recovery's .deploy/,
.github/, alembic/, frontend/, and sqlx/ surface as the canonical CI
+ deploy context; the tracera branch's pre-merge deploy surface was
deleted in favour of the airlock-recovery variant.

Closes: tracera-onboarding"

# 6. Push.  This is a force-push because the merge rewrites history.
git push -f origin merge/tracera-into-airlock
```

### 4b. Aggressive alternative: full allow-unrelated-histories merge

Use **only** if the operator confirms the entire tracera branch should
land on top of the airlock-recovery HEAD and the conflict surface is
acceptable. Expect a long, manual conflict-resolution session.

```bash
git checkout -b merge/tracera-full a1e22449a
git merge --allow-unrelated-histories \
    --no-commit feat/tracera-persistent-trace-repository
# Resolve every `<<<<<<<` marker.  Expect thousands.
git add -A
git commit -m "merge(tracera): full allow-unrelated-histories landing"
git push -f origin merge/tracera-full
```

### 4c. Subtree merge (cleanest if tracera is destined to live as a subdir)

```bash
git checkout -b merge/tracera-subtree a1e22449a
git merge -s recursive -X subtree \
    --allow-unrelated-histories \
    feat/tracera-persistent-trace-repository
# Resolve any remaining conflicts; push.
git push -f origin merge/tracera-subtree
```

---

## 5. Post-merge verification

- `cargo metadata --no-deps --format-version 1 | jq '.packages[].name'`
  should list both the airlock-recovery crates and the tracera crates.
- `cargo build --release` must be green.
- `pnpm install && pnpm -r build` (if `frontend/` is present) must be green.
- `docker build -f Dockerfile.local -t grapheon:test .` must succeed.
- Re-run the airlock-recovery smoke test (`./scripts/post-merge-smoke.sh`
  if present) before opening the PR.

---

## 6. Open questions for the operator

1. **What is the destination ref?** `airlock-recovery/...-main` (current
   canonical) or a freshly re-created `main`?
2. **What is the conflict resolution policy?** `ours` (airlock-recovery
   wins conflicts; cherry-pick tracera paths), `subtree` (tracera lives
   under `tracera/`), or full textual merge (expect thousands of
   conflicts)?
3. **Should the tracera branch continue to receive direct commits, or
   is this a one-shot onboarding of an existing frozen branch?**
4. **Is there a hard deadline?** The branch is 597 commits deep and the
   heap of deletions suggests an aborted rebase; resolving this in
   under a single working session is unlikely.

---

## 7. Why this is human-gated

- The merge will **rewrite history** (force-push required).
- The choice between 4a/4b/4c is a **policy decision** with very
  different blast radii (`ours` is safe but surgical; full merge is
  destructive; subtree is clean but reshapes the URL space).
- The conflict surface is too large for a `git merge` to resolve
  without human judgement.
- The remote has no current PR for this work, so there is no review
  thread to drop a bot reply into.

Machine lane status: **e511c9d** (SessionLedger packaging/viewer fix-ups)
shipped on `feat/sl-w44-reaudit`. Grapheon airlock-recovery HEAD is
**a1e22449a** and is clean. This handoff is the next concrete deliverable.
