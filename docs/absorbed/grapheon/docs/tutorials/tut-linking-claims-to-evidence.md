# Tutorial: Linking claims to evidence

## Prerequisites

Claims are assertions that contribute to satisfying an intent. Evidence is supporting data for a claim. In this tutorial you will create a claim, link two pieces of evidence (a test result and a metric value) to the claim, and verify that the claim is marked verified. The tutorial covers the full li

## Steps

Claims are assertions that contribute to satisfying an intent. Evidence is supporting data for a claim. In this tutorial you will create a claim, link two pieces of evidence (a test result and a metric value) to the claim, and verify that the claim is marked verified. The tutorial covers the full lifecycle of a claim from creation through verification.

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
