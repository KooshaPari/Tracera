# Wiki: Security

The security model is: all traffic is encrypted via TLS; all endpoints are authenticated via bearer tokens; all write endpoints are rate-limited per caller; all input is validated against the OpenAPI schema; all output is sanitized; all secrets are loaded from env vars; all logs are redacted for PII and secrets; all access to PHI is logged; all data is backed up; all backups are encrypted; all access to backups is logged.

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
