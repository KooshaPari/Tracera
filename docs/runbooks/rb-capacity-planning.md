# Runbook: Capacity planning

## Symptoms

The capacity is monitored via the metrics dashboard. The capacity threshold is 70% of the limit. When the capacity exceeds the threshold, the operator is notified via a Grafana alert. The operator should: add capacity, scale horizontally, scale vertically. The capacity dashboard is at dashboards/grapheon-capacity.json.

## Detection

The capacity is monitored via the metrics dashboard. The capacity threshold is 70% of the limit. When the capacity exceeds the threshold, the operator is notified via a Grafana alert. 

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
