# Graph node type: Claim

An assertion that contributes to satisfying an intent. Claims have a text and a confidence (0-1). Claims are linked to evidence. The number of verified claims divided by the total number of claims is the position (oracle coverage).

## Metadata

Type: Assertion, Properties: {id, intent_id, text, confidence, status}, Schema: claims table, API: POST /api/v1/claims, GET /api/v1/claims/:id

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
