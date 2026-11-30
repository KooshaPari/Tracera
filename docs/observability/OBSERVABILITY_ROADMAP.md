# Grapheon Observability Roadmap

**Doc ID**: OBS-ROADMAP-001  
**Status**: Active (C05 cluster remediation)  
**Last Updated**: 2026-07-07

---

## Current State (2026-07-07)

### C05 Cluster Scores

| Pillar | Area                          | Score     | Status                                                              |
| ------ | ----------------------------- | --------- | ------------------------------------------------------------------- |
| L41    | Structured logs               | 1/3       | Seeded in Rust server, not standardized across Python SDK           |
| L42    | OpenTelemetry                 | 2/3       | SDK wired (otel.rs), OTLP + batch processor, wired into subscriber  |
| L43    | Metrics emission              | 2/3       | Endpoint health metrics exist; Prometheus exporter not wired        |
| L44    | Distributed trace propagation | 2/3       | W3C tracecontext middleware active (trace_propagation.rs)           |
| L45    | Continuous profiling          | 0/3       | Not started                                                         |
| L46    | Error budgets / SLOs          | 1/3       | Documented in ALERTING.md; no automated enforcement                 |
| L48    | Alerting routing              | 1/3       | Strategy document exists; Alertmanager config not deployed          |
| L49    | Dashboard coverage            | 1/3       | Grafana dashboard stubs exist; no published dashboards              |
| L50    | Chaos / load testing          | 2/3       | Load test framework seeded (tests/chaos/basic_chaos.rs); k6 pending |
|        | **C05 Total**                 | **12/27** | **44% D (→ target 72% C)**                                          |

### Scoring Rubric

- **3/3** — Fully implemented, evidence-backed, automated
- **2/3** — Implemented with gaps or manual steps remain
- **1/3** — Started; major gaps remain
- **0/3** — Not started

---

## Q3 2026 Targets

| Pillar    | Current   | End-of-Q3 Target | Δ       |
| --------- | --------- | ---------------- | ------- |
| L41       | 1/3       | **3/3**          | +2      |
| L42       | 2/3       | **3/3**          | +1      |
| L43       | 2/3       | **3/3**          | +1      |
| L44       | 2/3       | **3/3**          | +1      |
| L45       | 0/3       | **1/3**          | +1      |
| L46       | 1/3       | **2/3**          | +1      |
| L48       | 1/3       | **2/3**          | +1      |
| L49       | 1/3       | **2/3**          | +1      |
| L50       | 2/3       | **3/3**          | +1      |
| **Total** | **12/27** | **22/27**        | **+10** |

**C05 target grade**: 22/27 = 81% **B**

---

## Phased Implementation Plan

### Phase 1: Foundation — Weeks 1–2 (Jul 7–18)

_Closing the critical 0/3 and 1/3 gaps._

| WP       | Pillar | Task                                                            | Owner    | Effort   |
| -------- | ------ | --------------------------------------------------------------- | -------- | -------- |
| WP-020   | L42    | Wire OTel SDK (otel.rs + subscriber integration)                | Platform | **Done** |
| WP-021   | L44    | Distributed tracing middleware (trace_propagation.rs)           | Platform | **Done** |
| WP-020b  | L42    | Instrument key handlers: coverage-matrix, impact, evidence CRUD | Platform | 2d       |
| WP-021b  | L44    | Add span attributes for artifact_id, relationship type          | Platform | 1d       |
| WP-ALERT | L48    | Alerting strategy doc → ALERTING.md                             | Platform | **Done** |
| WP-LOAD  | L50    | Basic chaos/load test harness                                   | Platform | **Done** |

**Deliverables Phase 1:**

- [x] otel.rs with OTLP exporter, batch processor, Drop guard
- [x] trace_propagation.rs with axum middleware + tests
- [x] docs/observability/ALERTING.md
- [x] tests/chaos/basic_chaos.rs (placeholders)
- [ ] Service-level metrics instrumentation in all API handlers
- [ ] HTTP span attributes (route, method, status code, error flag)

### Phase 2: Metrics & Dashboards — Weeks 3–4 (Jul 21–Aug 1)

_Bumping L43 and L49 to 3/3._

| WP       | Pillar | Task                                                                           | Owner    | Effort |
| -------- | ------ | ------------------------------------------------------------------------------ | -------- | ------ |
| WP-043a  | L43    | Wire Prometheus exporter (opentelemetry-prometheus or axum + prometheus crate) | Platform | 2d     |
| WP-043b  | L43    | Add histogram metrics: `http.server.duration`, `db.query.duration`             | Platform | 2d     |
| WP-043c  | L43    | Add counter metrics: `http.requests.total`, `db.queries.total` by route        | Platform | 1d     |
| WP-049a  | L49    | Create Grafana dashboard: Service Health (latency, error rate, throughput)     | Platform | 2d     |
| WP-049b  | L49    | Create Grafana dashboard: Trace Pipeline (ingest volume, storage throughput)   | Platform | 2d     |
| WP-046a  | L46    | Implement SLO burn-rate evaluation in Prometheus rules                         | Platform | 2d     |
| WP-LOAD2 | L50    | Run first k6 smoke test against /healthz and /readyz                           | Platform | 1d     |

**Deliverables Phase 2:**

- [ ] Prometheus /metrics endpoint exposed on grapheon-server
- [ ] Histogram + counter metrics in top-5 handlers
- [ ] Grafana dashboard JSON (Service Health, Trace Pipeline)
- [ ] Prometheus SLO burn-rate recording rules
- [ ] k6 smoke test results (baseline latency and throughput)

### Phase 3: Alerting & Profiling — Weeks 5–6 (Aug 4–15)

_Bumping L45, L46, L48 to target._

| WP       | Pillar | Task                                                            | Owner    | Effort |
| -------- | ------ | --------------------------------------------------------------- | -------- | ------ |
| WP-045a  | L45    | Add pyroscope/pprof agent instrumentation to Rust binary        | Platform | 3d     |
| WP-045b  | L45    | Configure continuous profiling for tracerta-server              | Platform | 1d     |
| WP-048a  | L48    | Deploy Alertmanager config (deploy/monitoring/alertmanager.yml) | Platform | 2d     |
| WP-048b  | L48    | Wire PagerDuty integration via Alertmanager receiver            | Platform | 1d     |
| WP-048c  | L48    | Create Slack webhook receiver for P2–P4 alerts                  | Platform | 1d     |
| WP-046b  | L46    | Error budget burn-rate alerts in Prometheus                     | Platform | 2d     |
| WP-049c  | L49    | Publish dashboards to Grafana Cloud / shared instance           | Platform | 1d     |
| WP-LOAD3 | L50    | Steady-state load test (30 min) + report                        | Platform | 3d     |

**Deliverables Phase 3:**

- [ ] Continuous profiling agent active (pprof endpoints)
- [ ] Alertmanager config with PagerDuty + Slack routing
- [ ] Prometheus SLO burn-rate alert rules deployed
- [ ] Published Grafana dashboards (alerts integrated)
- [ ] 30-min steady-state load test results

### Phase 4: Standardization — Weeks 7–8 (Aug 18–29)

_Bumping L41 to 3/3 and closing all remaining gaps._

| WP       | Pillar | Task                                                              | Owner    | Effort |
| -------- | ------ | ----------------------------------------------------------------- | -------- | ------ |
| WP-041a  | L41    | Standardize structured logging format across Rust + Python SDK    | Platform | 2d     |
| WP-041b  | L41    | Add `request_id`, `correlation_id`, `trace_id` to all log entries | Platform | 2d     |
| WP-041c  | L41    | JSON log output mode for production deployments                   | Platform | 1d     |
| WP-046c  | L46    | Error budget dashboard panel + weekly SLO report                  | Platform | 2d     |
| WP-LOAD4 | L50    | Failure injection test (network partitions, DB latency)           | Platform | 3d     |

**Deliverables Phase 4:**

- [ ] Unified log schema (JSON with correlation fields) across all crates
- [ ] Structured logging with trace correlation IDs
- [ ] Error budget dashboard panel
- [ ] Failure injection test results

---

## Ownership & Review Cadence

| Role                 | Responsibility                                             |
| -------------------- | ---------------------------------------------------------- |
| Platform Engineering | Implementation of all OTel/metrics/dashboard work          |
| SRE Rotation         | Alert routing, PagerDuty schedule, incident response       |
| Engineering Lead     | Weekly observability standup (Mon 10:00 UTC)               |
| All Teams            | Log structured data, use span context in all service calls |

---

## Risks & Mitigations

| Risk                                           | Likelihood | Impact | Mitigation                                                               |
| ---------------------------------------------- | ---------- | ------ | ------------------------------------------------------------------------ |
| OTel exporter adds latency at high throughput  | Medium     | High   | Use batch processor (already configured); tune batch size/interval       |
| Prometheus metrics cardinality explosion       | Low        | High   | Use bounded label sets; never put user IDs or trace IDs in metric labels |
| Profiling agent adds CPU overhead              | Medium     | Low    | Run profiling at 10s sampling; disable in high-throughput batch jobs     |
| Alert fatigue from burn-rate alerts            | Medium     | Medium | Tune burn-rate windows in Phase 2; use multi-window approach             |
| Chaos tests affect production-like environment | Low        | High   | Run all chaos/load tests in staging only                                 |

---

## Appendix: Service Inventory for Instrumentation

| Crate             | Type             | Priority | Instrumentation Status                      |
| ----------------- | ---------------- | -------- | ------------------------------------------- |
| `grapheon-server` | Rust / Axum      | P0       | OTel + tracing wired; handlers need metrics |
| `grapheon-mcp`    | Rust / MCP       | P1       | Not instrumented (Q4 target)                |
| `grapheon-edge`   | Rust / CF Worker | P1       | CF observability native                     |
| `src/tracertm/`   | Python / FastAPI | P2       | Basic logging only (Q4 target)              |
