# Tutorial: Computing position and velocity

## Prerequisites

Position is the ratio of verified claims to total claims for an intent. Velocity is the rate of position change. In this tutorial you will run the position and velocity endpoints over a series of iterations and see how the metrics change as you add verified claims. The tutorial introduces the concep

## Steps

Position is the ratio of verified claims to total claims for an intent. Velocity is the rate of position change. In this tutorial you will run the position and velocity endpoints over a series of iterations and see how the metrics change as you add verified claims. The tutorial introduces the concept of an iteration snapshot and explains why position and velocity are computed at the iteration level rather than at the live graph level.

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
