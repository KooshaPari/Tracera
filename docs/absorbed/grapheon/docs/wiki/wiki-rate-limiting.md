# Wiki: Rate limiting

Grapheon rate-limits per caller. The rate limit is configurable per endpoint. The default is 60 requests per minute for read endpoints and 10 requests per minute for write endpoints. The rate limiter is a token-bucket algorithm. The rate limiter is in-memory. A multi-instance deployment would need a shared rate limiter (e.g. Redis), which is not implemented at v1.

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
