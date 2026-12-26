# Graph node type: Sprint

A time window during which a set of iterations were committed. Sprints are derived from the iteration table. Sprints are not a first-class entity.

## Metadata

Type: Period, Properties: {id, start_at, end_at, intent_count, claim_count, evidence_count, mean_evidence_confidence}, Schema: derived from iterations table, API: GET /sdlc-pm/sprints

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
