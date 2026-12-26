# Wiki: Storage backends

Grapheon supports three storage backends: SQLite (the v1 default), Postgres (v2 for multi-node), and Neo4j (opt-in for high-claim-count workloads). The storage backend is selected by the GRAPHEON_STORE_BACKEND env var. Each backend implements the GraphStore trait. The backends are interchangeable; the application code does not depend on a specific backend. The SQLite backend is embedded; the Postgres backend is via sqlx::PgPool; the Neo4j backend is via the neo4rs crate.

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
