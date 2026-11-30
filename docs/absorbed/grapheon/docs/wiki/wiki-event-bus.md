# Wiki: Event bus

The event bus is implemented via NATS. The events are emitted from the storage layer on graph mutations. The events are JSON-encoded. The events are consumed by the mirror (which pushes to the foreign source), the events stream (which serves real-time updates to the browser), and the webhook delivery (which calls external HTTP endpoints). The event bus is optional; the service degrades gracefully when NATS is unreachable.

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
