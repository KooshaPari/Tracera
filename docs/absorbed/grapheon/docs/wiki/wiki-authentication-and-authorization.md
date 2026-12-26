# Wiki: Authentication and authorization

Grapheon uses bearer tokens for authentication. The tokens are JWTs signed with HS256. The tokens have a scope claim (read, write, admin). All write endpoints require write scope; all admin endpoints require admin scope; all read endpoints require read scope. The token verification is done in a tower middleware. The middleware rejects tokens with an invalid signature, an expired expiration, or an insufficient scope.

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
