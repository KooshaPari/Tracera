# Grapheon Alerting Strategy

**Doc ID**: OBS-ALERT-001  
**Status**: Draft (C05 L48 remediation — target 2/3)  
**Owner**: Platform Engineering

---

## 1. Per-Service SLO Definitions

| Service                    | SLO                   | Measurement                       | SLI Source                           | Window      |
| -------------------------- | --------------------- | --------------------------------- | ------------------------------------ | ----------- |
| **grapheon-server** (Rust) | 99.9% availability    | HTTP GET /healthz success rate    | Prometheus `up` / health-probe       | 30d rolling |
| **grapheon-server** (Rust) | 99.5% request success | HTTP 2xx/4xx vs 5xx ratio         | Axum response status histogram       | 7d rolling  |
| **grapheon-server** (Rust) | p99 latency < 500ms   | Request duration histogram (otel) | OpenTelemetry `http.server.duration` | 7d rolling  |
| **grapheon-api** (Python)  | 99.5% availability    | HTTP GET /health success rate     | Prometheus / health-probe            | 30d rolling |
| **grapheon-api** (Python)  | p99 latency < 1000ms  | Request duration                  | FastAPI instrumentation              | 7d rolling  |
| **grapheon-mcp** (Rust)    | 99.0% tool invocation | MCP tool success rate             | OTel `mcp.tool.duration`             | 7d rolling  |
| **grapheon-edge** (Rust)   | 99.9% uptime          | Edge function invocation          | Cloudflare Workers analytics         | 30d rolling |
| **Postgres**               | 99.95% availability   | Connection pool health            | PgBouncer / sqlx pool stats          | 30d rolling |

**Measurement methodology**: All SLIs are derived from OpenTelemetry metrics emitted by the instrumented services, aggregated via the OTel collector, and evaluated against burn-rate thresholds in Prometheus.

---

## 2. Error Budget Policy

### Budget Calculation

```
Error Budget = 1 - SLO
Budget Consumption = (Total events - Good events) / Total events
```

For a 99.9% SLO over a 30-day window:

- Total available error budget: 0.1% of requests (~43 minutes of downtime)
- Budget is consumed by 5xx responses, timeouts, and connectivity failures
- Budget resets on a **rolling 30-day window** (not calendar-month)

### Burn-Rate Alerting (Multi-Window, Multi-Burn-Rate)

| Burn Rate                                       | Duration | Severity     | Action                                                  |
| ----------------------------------------------- | -------- | ------------ | ------------------------------------------------------- |
| > 2x (consuming budget 2x faster than expected) | 1h       | **Warning**  | Investigate — possible partial degradation              |
| > 10x                                           | 5m       | **Critical** | Page on-call — active incident                          |
| > 2x                                            | 6h       | **Page**     | Budget will be fully consumed in < 12h if rate persists |
| > 1x (at or above budget consumption rate)      | 3d       | **Ticket**   | Plan remediation, schedule maintenance                  |

### Error Budget Interventions

| Budget Remaining | Action                                                                 |
| ---------------- | ---------------------------------------------------------------------- |
| > 50%            | Normal operations                                                      |
| 20%–50%          | Reduce deployment velocity; require secondary review for changes       |
| 5%–20%           | Freeze feature deployments; only critical patches and rollbacks        |
| > 0% and < 5%    | Incident review required; escalated change approval only               |
| 0% (exhausted)   | Emergency review with platform engineering; SLO redesign may be needed |

Bands are mutually exclusive: 50%, 20% and 5% each fall in exactly one band (the upper one),
and the `> 0% and < 5%` band deliberately excludes 0% so the exhausted row applies only at exactly
0%.

---

## 3. Alert Routing

### Severity Levels

| Level | Label         | Response Time | Route                                              | Example                               |
| ----- | ------------- | ------------- | -------------------------------------------------- | ------------------------------------- |
| P0    | Critical      | < 5 min       | **PagerDuty** (phone call + push) + Slack @channel | Service down, budget exhausted        |
| P1    | High          | < 15 min      | **PagerDuty** (push) + Slack @here                 | p99 latency > 2s, >5% error rate      |
| P2    | Medium        | < 1 hour      | **Slack** @sre-team                                | Burn rate > 2x for 1h, deploy failure |
| P3    | Low           | < 1 day       | **Slack** #grapheon-alerts                         | Certificate expiry < 30d, disk > 80%  |
| P4    | Informational | Best effort   | **Slack** #grapheon-logs                           | Low-severity deploy notification      |

### Routing Matrix

| Alert Source                           | P0 Route          | P1 Route          | P2 Route | P3/P4 Route |
| -------------------------------------- | ----------------- | ----------------- | -------- | ----------- |
| **Prometheus / Alertmanager**          | PagerDuty + Slack | PagerDuty + Slack | Slack    | Slack       |
| **Grafana** (metric thresholds)        | PagerDuty + Slack | PagerDuty + Slack | Slack    | Slack       |
| **NewRelic / Datadog** (APM)           | PagerDuty + Slack | PagerDuty + Slack | Slack    | Slack       |
| **OTel Collector** (grapheon-export)   | PagerDuty + Slack | PagerDuty + Slack | Slack    | Slack       |
| **Cloudflare Workers** (grapheon-edge) | PagerDuty + Slack | PagerDuty + Slack | Slack    | Slack       |
| **CI/CD** (deploy failures)            | PagerDuty + Slack | Slack             | Slack    | Slack       |
| **Certificate expiry**                 | n/a               | Slack P2          | Slack    | Slack       |

### Slack Channels

| Channel              | Purpose                       | Membership             |
| -------------------- | ----------------------------- | ---------------------- |
| `#grapheon-alerts`   | All P0–P3 alert notifications | Platform Engineering   |
| `#grapheon-logs`     | P4 info and deploy events     | Engineering team       |
| `#grapheon-incident` | Active incident coordination  | On-call + stakeholders |
| `#grapheon-sre`      | SRE team collaboration        | SRE rotation members   |

### PagerDuty Schedule

- **Primary on-call**: 1-week rotation, Mon→Mon handover at 10:00 UTC
- **Secondary (escalation)**: Engineering lead (fallback if primary unresponsive after 5 min)
- **Tertiary (emergency)**: Platform engineering manager
- **Follow-the-sun**: EU coverage (06:00–18:00 UTC), US coverage (14:00–02:00 UTC)

---

## 4. Alert Content Template

All alert notifications MUST include these fields:

```
Title:   [SEVERITY] [SERVICE] — Brief description
Service: grapheon-server / grapheon-api / grapheon-mcp / grapheon-edge
SLO:     <affected SLO name>
Summary: What is happening and why
Metric:  Current value vs threshold
Burn:    Error budget consumption rate (if applicable)
Link:    Grafana dashboard URL
Runbook: Link to runbook in docs/ops/
Owner:   @on-call
```

---

## 5. Runbook Links

| Runbook               | Path                                     | Covers                                              | Status                    |
| --------------------- | ---------------------------------------- | --------------------------------------------------- | ------------------------- |
| **Server Down**       | `docs/ops/runbooks/server-down.md`       | grapheon-server crash loop, OOM, DB connection loss | Planned (not yet written) |
| **High Latency**      | `docs/ops/runbooks/high-latency.md`      | p99 spike, slow queries, resource contention        | Planned (not yet written) |
| **Budget Exhaustion** | `docs/ops/runbooks/budget-exhaustion.md` | Error budget at 0%, SLO redesign                    | Planned (not yet written) |
| **Deploy Rollback**   | `docs/ops/ROLLBACK.md`                   | Rolling back a bad deployment                       | Available                 |
| **Cert Renewal**      | `docs/ops/runbooks/cert-renewal.md`      | TLS certificate expiry                              | Planned (not yet written) |

> **Note**: only `docs/ops/ROLLBACK.md` exists in this checkout; `docs/ops/runbooks/` has not been
> created yet, so the four `Planned` entries are placeholders for procedures still to be written.
> Until they land, the nearest available guidance is
> [`docs/ops/ROLLBACK.md`](../ops/ROLLBACK.md) for deploys and the alert payloads in section 4 of
> this document.

---

## 6. Future Enhancements (C05 L48 target 3/3)

- [ ] **Alertmanager config as-code**: Commit `deploy/monitoring/alertmanager.yml` with all routing rules
- [ ] **PagerDuty Terraform provider**: Manage schedules, escalation policies, and service integrations via IaC
- [ ] **Slack workflow integration**: Automated incident channel creation with `#grapheon-incident-<date>`
- [ ] **Runbook automation**: Semi-automated runbook execution via Rundeck or similar
- [ ] **Alert deduplication**: Group related alerts by trace ID via OTel span correlation
