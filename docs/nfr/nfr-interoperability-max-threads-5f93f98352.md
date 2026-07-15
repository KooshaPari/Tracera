# NFR-110: interoperability - max threads under 970

## Description

This non-functional requirement defines a interoperability quality attribute. The requirement is measurable via a script or test. The requirement is documented in the relevant runbook or ADR. The requirement is part of `just grade` in the affected repo. The requirement is reviewed in the architecture review.

The interoperability category captures the concern of measuring and maintaining a specific quality attribute across the Grapheon system. The Grapheon system is built on Rust (axum + sqlx + tower), supports SQLite/Postgres/Neo4j backends via the GraphStore trait, and exposes AI-DD endpoints (coverage matrix, impact, confidence, governance/spec-check, blast-radius, trace/forward|reverse/:id) plus health, evidence, SDLC PM, and org-intel endpoints.

The interoperability requirement is one of many NFRs across the system. The NFRs are organized by domain: storage, http, auth, observability, deploy, perf, security, reliability, data, api, ux, docs, testing, release, monitoring, migrations, concurrency, caching, rate-limit, errors, config, logging, tracing, metrics, ci-cd, deps, sql, network, tls, cors, policies, etc. The interoperability requirement is part of the broader NFR corpus.

The target is `max threads <= 970`. The target is measured via the relevant metric or test. The target is enforceable via the just grade recipe in the affected repo. The target is documented in the runbook or ADR.

## Acceptance criteria

- The NFR is measurable via a script or test
- The NFR is documented in the OpenAPI spec or a runbook
- The NFR is part of `just grade` in the affected repo
- The NFR is reviewed in the architecture review
- The NFR is enforced in CI
- The NFR is alerted on in production via Grafana
- The NFR is reviewed quarterly
- The NFR is documented in the relevant changelog when changed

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
- `docs/runbooks/` — operational runbooks
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
