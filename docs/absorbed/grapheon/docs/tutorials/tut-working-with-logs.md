# Tutorial: Working with logs

## Prerequisites

The logs are emitted as structured JSON. In this tutorial you will set up a Loki backend, scrape the logs from the JSON output, and query the logs in Grafana. The tutorial covers the log label schema and explains the redaction rules.

## Steps

The logs are emitted as structured JSON. In this tutorial you will set up a Loki backend, scrape the logs from the JSON output, and query the logs in Grafana. The tutorial covers the log label schema and explains the redaction rules.

## Verification

After completing the tutorial, verify the result by:

1. Running `just status` to confirm the service is up
2. Running `curl http://127.0.0.1:8080/health` to confirm the health endpoint
3. Running the specific verification command described in the tutorial

## Troubleshooting

If the tutorial does not work as expected:

1. Check the service logs: `tail -50 ~/Library/Logs/grapheon/grapheon-stderr.log`
2. Check the service status: `launchctl list | grep grapheon`
3. Check the database: `sqlite3 ~/CodeProjects/Phenotype/Data/grapheon/grapheon.db ".tables"`

## See also

- `docs/specs/` — endpoint contracts
- `docs/adrs/` — architectural decisions
- `docs/runbooks/` — operational runbooks
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
