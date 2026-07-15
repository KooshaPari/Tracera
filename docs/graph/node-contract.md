# Graph node type: Contract

A formal specification of a claim's interface. Contracts define inputs, outputs, and invariants. Contracts are linked to claims. The contract is a verification mechanism.

## Metadata

Type: Specification, Properties: {id, claim_id, schema, invariants[]}, Schema: contracts table, API: GET /api/v1/claims/:id/contracts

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
