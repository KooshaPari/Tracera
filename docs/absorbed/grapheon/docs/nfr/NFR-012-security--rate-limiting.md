# NFR-012: Security — rate limiting

## Description

All endpoints are rate-limited per caller. The default rate limit is 60 req/min for read endpoints and 10 req/min for write endpoints. The rate limit is configurable per endpoint. The rate limiter is a token-bucket algorithm. The rate limiter emits a 429 response with a Retry-After header when the rate limit is exceeded.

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
