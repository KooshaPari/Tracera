# Runbook: incident pattern 1741

## Symptoms

The condition manifests as degraded service behavior. The user-facing symptom is documented in the alerts dashboard. The internal symptom is documented in the metrics dashboard. The on-call engineer should consult this runbook when the corresponding alert fires.

## Detection

The detection mechanism is the Prometheus alert. The alert is configured in Grafana. The alert is routed to PagerDuty. The alert is also routed to Slack. The alert includes a link to this runbook. The alert is documented in the alerts dashboard.

## Resolution

The operator takes the following steps in order:

1. Check the service health: `curl http://127.0.0.1:8080/health`
2. Check the logs: `tail -50 ~/Library/Logs/grapheon/grapheon-stderr.log`
3. Apply the mitigation described above
4. Verify the mitigation worked: `curl http://127.0.0.1:8080/health`
5. Update the incident ticket with the resolution

## Escalation

If the resolution does not work after 30 minutes, escalate to:

1. The platform team via Slack `#platform-oncall`
2. The Grapheon maintainer via Slack `#grapheon-maintainers`
3. The CTO via PagerDuty

## See also

- `docs/specs/` — endpoint contracts
- `docs/adrs/` — architectural decisions
- `docs/postmortems/` — past incidents
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
