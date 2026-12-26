# Tutorial: Writing your first intent

## Prerequisites

An intent is a top-level goal or project aim. In this tutorial you will write your first intent via the REST API, retrieve it, and link a claim to it. You will use the OpenAPI spec to discover the API surface, curl to issue requests, and jq to format the responses. The tutorial is interactive; you c

## Steps

An intent is a top-level goal or project aim. In this tutorial you will write your first intent via the REST API, retrieve it, and link a claim to it. You will use the OpenAPI spec to discover the API surface, curl to issue requests, and jq to format the responses. The tutorial is interactive; you can copy the commands into a terminal.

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
