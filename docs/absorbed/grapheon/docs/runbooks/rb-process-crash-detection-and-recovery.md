# Runbook: Process crash detection and recovery

## Symptoms



## Detection

Detect the process crash via launchd KeepAlive (or Kubernetes liveness probe). The launchd plist `KeepAlive` is set to `true` so launchd restarts the process automatically. On Kubernetes, the liveness probe `GET /healthz` returns 200 when up, fails when down, and Kubernetes restarts the pod after the failureThreshold. The recovery time target is 30 seconds. The recovery is documented in the runbook. The runbook describes the steps: check the process is running, check the health endpoint, check t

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
