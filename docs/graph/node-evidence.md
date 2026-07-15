# Graph node type: Evidence

A piece of supporting data for a claim. Evidence can be a test, a metric, a log, a document, or any other artifact. Evidence has a kind (test, metric, log, document, etc.) and a URL.

## Metadata

Type: Data, Properties: {id, claim_id, kind, url, status}, Schema: evidence table

## Storage

Persisted in the corresponding database table. Indexed by id. Soft-deletable (deleted_at column).

## API

Exposed via the corresponding REST endpoint. Idempotent on id for read endpoints. Idempotent on (idempotency-key, endpoint) for write endpoints. Rate-limited per caller.

## Relationships

- Linked to other graph nodes via edges in the edges table
- Indexed for efficient graph traversal (BFS, DFS) via the (from_id, to_id) composite index
- Cascading delete on parent deletion (configurable via GRAPHEON_CASCADE_DELETE env var)

## See also

- `docs/specs/` — endpoint contracts
- `docs/adrs/` — architectural decisions
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
