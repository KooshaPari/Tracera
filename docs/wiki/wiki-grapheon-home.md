# Wiki: Grapheon home

Grapheon is the claims-graph store and service for the Phenotype platform. It is a Rust-based service that exposes AI-DD endpoints (coverage matrix, impact, confidence, governance/spec-check, blast-radius, trace/forward|reverse/:id) plus health, evidence, SDLC PM, and org-intel endpoints. The service is built on Axum + SQLx and supports SQLite (v1), Postgres (v2), and Neo4j (opt-in). The GraphStore trait abstracts the storage backend. The service is deployed via launchd on a single Tailscale node, with a plan to deploy via Kubernetes for production.

## See also

- [Glossary](#glossary)
- [Architecture overview](#architecture-overview)
- [Storage backends](#storage-backends)
- [Authentication and authorization](#authentication-and-authorization)
- [Observability](#observability)
- [Deployment topology](#deployment-topology)
- `docs/specs/` — endpoint contracts
- `docs/adrs/` — architectural decisions
- `docs/runbooks/` — operational runbooks
- `docs/tutorials/` — hands-on tutorials
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
