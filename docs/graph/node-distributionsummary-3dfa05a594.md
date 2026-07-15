# Graph node type: DistributionSummary

A graph node of kind DistributionSummary. The node is part of the Grapheon claims-graph. The node is persisted in the corresponding database table. The node is indexed by id. The node is accessible via the corresponding REST endpoint. The node is part of the broader Grapheon system that exposes claims-graph capabilities to the Phenotype platform.

## Metadata

Type: DistributionSummary, Properties: depends on kind, Schema: depends on kind, API: depends on kind, Id: uuid, CreatedAt: timestamp, UpdatedAt: timestamp

## Storage

Persisted in the corresponding database table. Indexed by id. Soft-deletable (deleted_at column). Cascading delete on parent deletion is configurable via GRAPHEON_CASCADE_DELETE.

## API

Exposed via the corresponding REST endpoint under . Idempotent on id for read endpoints. Idempotent on (idempotency-key, endpoint) for write endpoints. Rate-limited per caller.

## Relationships

- Linked to other graph nodes via edges in the edges table
- Indexed for efficient graph traversal (BFS, DFS) via the (from_id, to_id) composite index
- Cascading delete on parent deletion (configurable via GRAPHEON_CASCADE_DELETE)
- Reverse edges are computed at query time via a join

## See also

-  — endpoint contracts
-  — architectural decisions
-  — cross-project governance
