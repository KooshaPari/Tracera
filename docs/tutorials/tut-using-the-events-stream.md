# Tutorial: Using the events stream

## Prerequisites

The events stream provides real-time updates when the graph changes. In this tutorial you will subscribe to the events stream and see the events as you create, update, and delete artifacts. The tutorial covers the SSE protocol and explains the Last-Event-ID header for replay.

## Steps

The events stream provides real-time updates when the graph changes. In this tutorial you will subscribe to the events stream and see the events as you create, update, and delete artifacts. The tutorial covers the SSE protocol and explains the Last-Event-ID header for replay.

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
