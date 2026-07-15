# NFR-004: Performance — memory footprint

## Description

The service must run with a resident memory footprint under 512 MB for a graph with up to 100,000 nodes. The memory footprint is measured at steady state with no active traffic.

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
