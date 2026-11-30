# Tutorial: Getting started with Grapheon in 5 minutes

## Prerequisites

This tutorial walks you through installing Grapheon, starting the server, creating your first intent, and verifying it with the OpenAPI spec. By the end you will have a running Grapheon instance with a real claim graph that you can query via the REST API. The tutorial assumes a Unix-like operating s

## Steps

This tutorial walks you through installing Grapheon, starting the server, creating your first intent, and verifying it with the OpenAPI spec. By the end you will have a running Grapheon instance with a real claim graph that you can query via the REST API. The tutorial assumes a Unix-like operating system (Linux or macOS) and a recent version of either Cargo or a pre-built binary.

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
