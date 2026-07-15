# NFR-001: Performance — p99 latency

## Description

All endpoints must have a p99 latency under 200ms for a graph with up to 10,000 nodes. The latency is measured at the HTTP layer (from request received to response sent). The latency does not include time spent in the tower middleware for tracing, CORS, compression, or request ID generation.

## Acceptance criteria

- The NFR is measurable via a script or test
- The NFR is documented in the OpenAPI spec or a runbook
- The NFR is part of `just grade` in the affected repo
- The NFR is reviewed in the architecture review

## Dependencies

- `grapheon-server` crate for the HTTP layer
- `grapheon-store` trait for the storage abstraction
- `grapheon-observability` for the metrics and logs
- `tracing` crate for the structured logging
- `metrics` crate for the metrics

## See also

- `docs/specs/` — endpoint contracts
- `docs/adrs/` — architectural decisions
- `docs/runbooks/` — operational runbooks
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
