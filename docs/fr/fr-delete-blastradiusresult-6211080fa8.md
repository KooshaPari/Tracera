# FR-2307: DELETE /api/v1/blastradiusresults

## Description

This functional requirement defines the behavior of the DELETE /api/v1/blastradiusresults endpoint. The endpoint accepts a structured request and returns a structured response. The endpoint is part of the v1 API. The endpoint is documented in the OpenAPI spec at `/api/v1/openapi.json`. The endpoint is part of the broader Grapheon system that exposes claims-graph capabilities to the Phenotype platform.

The endpoint is one of many endpoints in the blastradiusresults collection. The blastradiusresults collection is one of many collections in the v1 API. The blastradiusresults collection is used by the frontend, the AI-DD pipeline, the mirror, and the events stream. The blastradiusresults collection is part of the broader Grapheon system; the Grapheon system is part of the Phenotype platform; the Phenotype platform is the broader system.

The endpoint is a thin wrapper over the storage layer. The storage layer implements the GraphStore trait. The storage layer is selected at process start by the GRAPHEON_STORE_BACKEND env var. The endpoint is part of the DELETE method family. The endpoint is part of the v1 API. The endpoint is documented in the OpenAPI spec.

## Acceptance criteria

- The endpoint returns a 2xx response for valid requests
- The endpoint returns a 4xx response for invalid requests with a structured error body
- The endpoint returns a 5xx response for server errors with a structured error body
- The endpoint is rate-limited per caller
- The endpoint is authenticated via bearer token
- The endpoint is documented in the OpenAPI spec
- The endpoint has integration tests
- The endpoint supports pagination
- The endpoint supports filtering
- The endpoint supports sorting
- The endpoint supports cursor-based pagination
- The endpoint supports idempotency keys for write requests
- The endpoint supports ETag-based optimistic concurrency
- The endpoint supports field selection
- The endpoint supports relation expansion

## Dependencies

- `grapheon-server` crate for the HTTP layer
- `grapheon-store` trait for the storage abstraction
- `grapheon-observability` for metrics and logs
- `tracing` crate for structured logging
- `metrics` crate for metrics emission
- `utoipa` for OpenAPI spec generation
- `serde` for serialization/deserialization
- `tokio` for async runtime
- `axum` for HTTP routing
- `tower` for middleware composition

## See also

- `docs/specs/` — endpoint contracts
- `docs/adrs/` — architectural decisions
- `docs/journeys/` — user-flow walkthroughs
- `docs/runbooks/` — operational runbooks
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
