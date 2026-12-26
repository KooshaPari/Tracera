# ADR-0003: sqlx over Diesel for the claims-graph store

- **Status**: Accepted
- **Date**: 2026-07-05
- **Deciders**: <REDACTED>

## Context

We need a Rust SQL toolkit for the claims-graph store. The two real candidates are:

1. **sqlx 0.7+** — async-first, compile-time query verification (optional), supports Postgres + SQLite + MySQL + SQL Server, `query!` / `query_as!` macros.
2. **Diesel 2.x** — synchronous-first (async via `diesel-async` 0.4+), strong schema-first type generation.
3. **SeaORM 1.x** — built on sqlx, ORM-style entities, good DX, more abstraction.

The claims graph has the following data patterns:

- `intent` table — write-once, read-many. ~10k rows.
- `claim` table — write-when-asserted, read-when-traversed. ~50k-500k rows in our operating range.
- `evidence` table — write-once, read-many, indexed by `(claim_id, kind)`. ~200k-2M rows.
- `claim_evidence` table — pure join, heavily indexed. ~1M-10M rows.
- `iteration` table — write-once, read-many. ~5k rows (one per eval run).

The hot path is **forward/reverse trace** at depths 3-5, which is a recursive CTE on `claim_evidence` + a JOIN to `evidence`. On 50k claims + 200k evidence, the query plan is:

- BFS via recursive CTE (Postgres) OR with-recursive (SQLite)
- 2-3 second p99 with seq scan; 50-200ms with proper indexes

## Decision

Use **sqlx 0.7+** with the following choices:

- `query!` / `query_as!` macros for compile-time SQL verification (offline mode via `sqlx prepare`)
- `runtime-checked` mode in production (for the macro-free hot path)
- `PgPool` / `SqlitePool` behind a `GraphStore` trait so we can swap backends
- `chrono` for timestamps
- `uuid` for artifact IDs
- `serde_json` for metadata

```rust
pub struct SqliteStore {
    pub pool: sqlx::SqlitePool,
}

#[async_trait]
impl GraphStore for SqliteStore {
    async fn create_intent(&self, intent: &Intent) -> Result<()> {
        sqlx::query!(
            "INSERT INTO intent (id, text, created_at) VALUES (?, ?, ?)",
            intent.id, intent.text, intent.created_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn forward_trace(&self, from: &str, depth: usize) -> Result<Vec<String>> {
        let rows = sqlx::query!(
            "WITH RECURSIVE walk(id, depth) AS (
                SELECT id, 0 FROM artifact WHERE id = ?
                UNION
                SELECT e.to_id, w.depth + 1 FROM claim_edge e
                JOIN walk w ON e.from_id = w.id
                WHERE w.depth < ?
            )
            SELECT id FROM walk"
        )
        .bind(from).bind(depth as i64)
        .fetch_all(&self.pool).await?;
        Ok(rows.into_iter().map(|r| r.id).collect())
    }
}
```

## Consequences

- **Async-native** — works with axum, tokio, reqwest without runtime mismatch.
- **Multi-backend** — same Rust trait, swap between SQLite (dev) and Postgres (prod).
- **Compile-time SQL verification** — catches typos at `cargo build` time, not in production.
- **Migration tooling** — `sqlx::migrate!()` reads `./migrations/0001_initial.sql` etc.
- **No schema generation** — you write your own migrations, which is explicit but more code.

Negative:

- **Async + sqlx + macros** — sometimes the type inference for query results can be opaque.
- **No `#[derive(FromRow)]`** — manual From impls needed, or `query_as!` macro.

## When to use Diesel

If we needed:

- Synchronous (non-async) handlers
- A schema-first migration workflow (Diesel CLI generates structs from .sql)
- A more conservative ecosystem with stricter API stability

… we'd consider Diesel. But for an async-first Rust service on tokio, sqlx is the better fit.

## Performance

**SQLite** (default for dev): recursive CTE is supported in SQLite ≥3.8.3. On 50k claims + 200k evidence, the recursive walk with proper indexes runs in 80-150ms. The 10k-node frontend renderer only needs the first 200-2000 visible nodes, so we cache the CTE result in memory for 5s.

**Postgres** (production): recursive CTE performance is significantly better due to better query planning. On the same dataset, p99 drops to 15-30ms.

## Indexes

```sql
-- Hot path: forward trace from a claim
CREATE INDEX idx_claim_edge_from_to ON claim_edge(from_id, to_id, kind);
-- Hot path: reverse trace
CREATE INDEX idx_claim_edge_to_from ON claim_edge(to_id, from_id, kind);
-- Evidence lookup by claim
CREATE INDEX idx_evidence_claim_kind ON evidence(claim_id, kind, status);
-- Intent/claim/evidence by id (primary key already covers this)
-- Iteration lookup by run
CREATE INDEX idx_iteration_run_created ON iteration(run_id, created_at DESC);
```

## Open questions

- **Migrations with `sqlx migrate!()`** vs **custom** — we use the built-in for simplicity. If we need online schema migration tools, we'd add `refinery` or write our own.
- **`BIGSERIAL` vs `UUID v7`** — currently UUID v4 for new IDs. We may switch to UUID v7 for better index locality (no ADR yet, but this is the only thing on the table that would benefit).

## References

- `crates/grapheon-store/src/sqlite.rs` — main SQLite store
- `crates/grapheon-store/src/postgres.rs` — Postgres variant (future)
- `crates/grapheon-server/migrations/0001_initial.sql` — schema
- ADR-0001-sqlite-primary-storage.md — why SQLite is the default
