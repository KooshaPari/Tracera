# Wiki: FAQ

Q: Why Rust? A: Performance, type safety, ecosystem fit. Q: Why SQLite? A: Simplicity, single-file backup, transactional semantics. Q: Why Axum? A: Ecosystem fit, integration with Tokio. Q: Why sqlx? A: Async-native, compile-time query verification. Q: Why no ORM? A: ORMs abstract the wrong thing for our workload. Q: Why no GraphQL? A: REST is sufficient and our API is well-defined. Q: Why no gRPC? A: REST is sufficient and our callers are browsers and services, not polyglot microservices.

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
