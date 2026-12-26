# Graph node type: Intent

A top-level goal or project aim. Examples: 'Build a TODO CLI', 'Refactor the auth system'. Each intent has zero or more claims. The intent is the root of a claim tree. The intent is the unit of measure for position (oracle coverage).

## Metadata

Type: Goal, Properties: {id, text, parent_intent_id?}, Schema: intents table, API: POST /api/v1/intents, GET /api/v1/intents/:id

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
