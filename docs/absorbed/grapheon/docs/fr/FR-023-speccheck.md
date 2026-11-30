# FR-023: SpecCheck

## Description

POST /api/v1/governance/spec-check returns the spec check results for an iteration. The response is a list of {spec_id, satisfied, evidence_count, evidence_ids, satisfaction_score}. The endpoint is idempotent. The endpoint is rate-limited per caller. The endpoint requires read scope.

The endpoint is documented in the OpenAPI spec at `/api/v1/openapi.json` and the Swagger UI at `/api/v1/docs`. The spec is the source of truth for the API contract. The endpoint is part of the v1 API. The version is in the path prefix `/api/v1/`. A breaking change requires a new v2 prefix.

## Acceptance criteria

- The endpoint returns a 2xx response for valid requests
- The endpoint returns a 4xx response for invalid requests with a structured error body
- The endpoint returns a 5xx response for server errors with a structured error body
- The endpoint is rate-limited per caller
- The endpoint is authenticated via bearer token
- The endpoint is documented in the OpenAPI spec
- The endpoint has integration tests

## Dependencies

- `grapheon-server` crate for the HTTP layer
- `grapheon-store` trait for the storage abstraction
- `tracing` crate for the structured logging
- `metrics` crate for the metrics
- `utoipa` for the OpenAPI spec generation

## See also

- `docs/specs/` — endpoint contracts
- `docs/adrs/` — architectural decisions
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
