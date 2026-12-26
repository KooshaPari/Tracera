# Runbook: Post-mortem after P1

## Symptoms

The post-mortem is written within 5 business days of the incident. The post-mortem template is: summary, timeline, root cause, contributing factors, resolution, lessons learned, action items. The post-mortem is reviewed by the team. The post-mortem is public. The post-mortem is stored in docs/postmortems/.

## Detection

The post-mortem is written within 5 business days of the incident. The post-mortem template is: summary, timeline, root cause, contributing factors, resolution, lessons learned, action items. The post-mortem is reviewed by the team. The post-mortem is public. The post-mortem is stored in docs/postmortems/.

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
