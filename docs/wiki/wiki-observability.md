# Wiki: Observability

Grapheon is observable via metrics, logs, and traces. The metrics are Prometheus-compatible and exposed at /metrics. The logs are structured JSON and emitted via the tracing crate. The traces are OpenTelemetry-compatible and emitted via the tracing crate's OpenTelemetry exporter (feature-flagged). The observability stack is the Grafana LGTM stack: Loki for logs, Grafana for dashboards, Tempo for traces, Mimir/Prometheus for metrics.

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
