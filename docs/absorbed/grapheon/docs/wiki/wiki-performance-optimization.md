# Wiki: Performance optimization

The performance optimization strategies are: (1) use sqlx with compile-time query verification; (2) use the bounded BFS for trace; (3) cache the coverage matrix; (4) use gzip compression; (5) use SSE for streaming; (6) use the in-memory storage for tests; (7) profile with cargo flamegraph; (8) benchmark with criterion.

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
