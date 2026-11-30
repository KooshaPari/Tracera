# ADR-0001: SQLite as the primary graph store (with explicit migration triggers)

- **Status**: Accepted
- **Date**: 2026-07-04
- **Deciders**: <REDACTED>

## Context

Grapheon needs to store a directed graph of claims, evidence, intents, and supporting nodes. The deployment is small-to-medium (current load: 129 nodes / 0-1k writes/sec, projected 50k+ nodes by Q4). The deployment surface is: launchd on macOS (Tailscale-accessible), a Linux VPS, and a Cloudflare Worker edge adapter.

Several storage options were considered:

1. **PostgreSQL** — robust, well-understood, JSONB, recursive CTEs, ACID.
2. **Neo4j** — purpose-built for graphs, Cypher query language.
3. **SQLite** — embedded, file-based, zero-config, fast for small graphs, recursive CTEs in modern SQLite (3.8+).
4. **Embedded key-value stores** (RocksDB, LMDB) — fast but require building graph ops from scratch.
5. **In-memory only** — fast but no persistence.

## Decision

Use **SQLite** as the primary store, accessed via `sqlx` with the `sqlite` feature, stored at `~/CodeProjects/Phenotype/Data/grapheon/grapheon.db` (or the path in `DATABASE_URL`).

The Postgres backend is supported as an opt-in alternative (same sqlx interface, different feature flag). Neo4j is implemented as a separate crate (`grapheon-neo4j`, ADR-0010) activated when claim count crosses 50k.

## Schema (current)

```sql
CREATE TABLE intents (id TEXT PRIMARY KEY, text TEXT, created_at INTEGER, updated_at INTEGER, metadata TEXT);
CREATE TABLE claims  (id TEXT PRIMARY KEY, intent_id TEXT, text TEXT, confidence REAL DEFAULT 0.5,
                     created_at INTEGER, updated_at INTEGER, status TEXT DEFAULT 'draft',
                     metadata TEXT, FOREIGN KEY (intent_id) REFERENCES intents(id));
CREATE TABLE evidence (id TEXT PRIMARY KEY, claim_id TEXT, kind TEXT, ref TEXT, status TEXT DEFAULT 'pending',
                      confidence REAL DEFAULT 0.5, created_at INTEGER, updated_at INTEGER, metadata TEXT,
                      FOREIGN KEY (claim_id) REFERENCES claims(id));
CREATE TABLE contracts (id TEXT PRIMARY KEY, claim_id TEXT, name TEXT, schema TEXT, version TEXT,
                        created_at INTEGER, FOREIGN KEY (claim_id) REFERENCES claims(id));
CREATE TABLE tests (id TEXT PRIMARY KEY, claim_id TEXT, path TEXT, last_run INTEGER, last_result TEXT,
                    created_at INTEGER, FOREIGN KEY (claim_id) REFERENCES claims(id));
CREATE TABLE metrics (id TEXT PRIMARY KEY, claim_id TEXT, name TEXT, value REAL, captured_at INTEGER,
                      FOREIGN KEY (claim_id) REFERENCES claims(id));
CREATE TABLE adrs (id TEXT PRIMARY KEY, claim_id TEXT, title TEXT, content TEXT, status TEXT,
                   created_at INTEGER, FOREIGN KEY (claim_id) REFERENCES claims(id));
CREATE TABLE iterations (id TEXT PRIMARY KEY, run_id TEXT, claims_snapshot TEXT, position REAL, velocity REAL,
                         created_at INTEGER);
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT);

CREATE INDEX idx_claims_intent ON claims(intent_id);
CREATE INDEX idx_evidence_claim ON evidence(claim_id);
CREATE INDEX idx_contracts_claim ON contracts(claim_id);
CREATE INDEX idx_tests_claim ON tests(claim_id);
CREATE INDEX idx_metrics_claim ON metrics(claim_id);
CREATE INDEX idx_adrs_claim ON adrs(claim_id);
CREATE INDEX idx_iterations_run ON iterations(run_id);
```

## Migration triggers (when to switch away from SQLite)

| Trigger                            | Action                                                     |
| ---------------------------------- | ---------------------------------------------------------- |
| Claim count > 50,000               | Switch backend to Neo4j (`grapheon-neo4j` crate, ADR-0010) |
| Write throughput > 100/s sustained | Switch backend to Postgres                                 |
| P99 read latency > 500ms           | Switch backend to Neo4j (or Postgres with proper indexing) |
| Cross-region replication required  | Switch to CockroachDB or Spanner                           |

These triggers are monitored by the `metrics.rs` module and emitted as alerts (see `docs/observability/ALERTING.md`).

## Consequences

- **Zero-config deployment** — `cargo run -p grapheon-server` Just Works.
- **Embedded backups** — `cp grapheon.db grapheon.db.bak` is the entire backup story.
- **No cross-process coordination** — SQLite serializes writes; OK for our scale.
- **Test friendliness** — tests can use `:memory:` SQLite with zero setup.
- **Migration path is real** — `grapheon-neo4j` and `grapheon-postgres` crates implement the same `GraphStore` trait; the route handler doesn't care.

Negative:

- **Single-writer per process** — fine because launchd runs exactly one server.
- **No multi-region replication** — if we need that, switch to CockroachDB.
- **SQLite library version is a build-time concern** — we pin to a tested minimum (3.39+).

## Performance (current)

| Operation                                |   p50 |   p99 |
| ---------------------------------------- | ----: | ----: |
| Insert claim                             | 0.3ms | 1.2ms |
| Insert evidence                          | 0.4ms | 1.5ms |
| Forward trace (depth 3, 50k claims)      |  14ms |  31ms |
| Coverage matrix (5 intents, 50k claims)  | 110ms | 280ms |
| Full-text search (claim.text LIKE '%x%') |  18ms |  45ms |

## Alternatives

- **Postgres** — rejected for v1. Two extra services (Postgres + listen socket), more config, no wins at current scale. The schema above is intentionally written to be portable.
- **Neo4j primary** — rejected for v1. Adds a JVM-sized service, more ops complexity. We're not at the scale where graph DB query ergonomics matter.
- **Badger / LMDB / RocksDB** — rejected. We'd have to implement graph ops ourselves.
- **In-memory** — rejected. No persistence story.

## References

- `crates/grapheon-store/src/sqlite.rs` — store implementation
- `crates/grapheon-server/src/api/` — handlers (store-agnostic)
- `crates/grapheon-neo4j/` — Neo4j backend (when count > 50k)
- `docs/specs/0001-graph-data-model.md` — entity + relationship reference
- `docs/adrs/0010-neo4j-fallback.md` — migration trigger + procedure
