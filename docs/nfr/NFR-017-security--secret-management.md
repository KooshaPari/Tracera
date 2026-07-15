# NFR-017: Security — secret management

## Description

All secrets are loaded from environment variables. The secrets are not committed to the repository. The secrets are not logged. The secrets are not included in error messages. The secrets are rotated quarterly.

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
