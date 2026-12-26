# Wiki: Deployment topology

The v1 deployment topology is a single Tailscale node with a launchd-managed Grapheon process. The process listens on 0.0.0.0:8080. The Tailscale certificate provides TLS. The Caddy reverse proxy on the same node can also serve the grapheon-frontend. The v2 deployment topology is a Kubernetes cluster with a Helm chart for the service, a separate chart for the observability stack, and an ingress for external access.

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
