# Tutorial: Computing coverage matrix

## Prerequisites

The coverage matrix is the cross product of intents and the evidence that covers them. In this tutorial you will compute the coverage matrix for a set of intents and see how the matrix is structured (intent → claim → evidence tree). The tutorial explains the matrix caching behavior and the truncatio

## Steps

The coverage matrix is the cross product of intents and the evidence that covers them. In this tutorial you will compute the coverage matrix for a set of intents and see how the matrix is structured (intent → claim → evidence tree). The tutorial explains the matrix caching behavior and the truncation behavior.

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
