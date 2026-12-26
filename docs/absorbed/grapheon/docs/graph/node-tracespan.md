# Graph node type: TraceSpan

A single OpenTelemetry span. Trace spans are emitted from the HTTP layer and the storage layer. Trace spans are aggregated by Tempo.

## Metadata

Type: Telemetry, Properties: {trace_id, span_id, parent_span_id, name, start_at, duration_ms, attributes}, Schema: external OTel store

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
