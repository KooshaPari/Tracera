# Wiki: Architecture overview

Grapheon is a Rust workspace with 6 crates: grapheon-server (the main HTTP service), grapheon-edge (a Cloudflare Worker edge adapter), graphtron-mcp (an MCP stdio server for AI agent integration), grapheon-nats (a NATS event bus), grapheon-neo4j (a Neo4j storage adapter), and grapheon-minio (a MinIO/S3 raw payload storage). The crates share a workspace and a migration directory. The crates are independently deployable. The grapheon-server is the canonical implementation; the others are opt-in extensions.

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
