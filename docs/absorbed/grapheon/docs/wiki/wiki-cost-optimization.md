# Wiki: Cost optimization

The cost optimization strategies are: (1) use SQLite instead of Postgres where possible; (2) cache responses aggressively; (3) rate-limit aggressively; (4) use compressed responses; (5) archive old data; (6) use spot instances for non-prod; (7) use reserved instances for prod. The cost is monitored via the cloud provider's billing dashboard.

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
