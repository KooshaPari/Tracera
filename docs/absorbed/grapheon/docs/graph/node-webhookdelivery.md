# Graph node type: WebhookDelivery

A delivery of an event to a webhook endpoint. Webhook deliveries are retried up to 3 times on failure. Webhook deliveries are logged.

## Metadata

Type: Notification, Properties: {id, endpoint_id, event_id, status, attempts, last_attempt_at}, Schema: webhook_deliveries table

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
