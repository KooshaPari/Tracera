# Graph node type: Tag

A label attached to intents, claims, or evidence. Tags are used for grouping and filtering. Tags are namespaced. A tag is a string of the form 'namespace:value'.

## Metadata

Type: Label, Properties: {id, target_id, target_type, key, value}, Schema: tags table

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
