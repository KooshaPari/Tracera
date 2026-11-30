# Wiki: Disaster recovery

The disaster recovery posture is: RPO=1 hour, RTO=15 minutes. The backup is via Litestream for SQLite (WAL shipping to S3). The backup retention is 7 days for hourly backups, 30 days for daily backups, 1 year for weekly backups. The restore is tested weekly. The DR drill is quarterly. The DR runbook is documented.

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
