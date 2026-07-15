# Wiki: Caching

Grapheon caches several things: the coverage matrix (60 seconds, keyed by intent_ids), the spec check results (60 seconds, keyed by iteration_id), the OpenAPI spec (in-memory, regenerated on startup), and the rate limit buckets (in-memory, refilled at the configured rate). The caches are in-memory; a multi-instance deployment would need a shared cache (e.g. Redis), which is not implemented at v1.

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
