# Tutorial: Computing confidence

## Prerequisites

Confidence is the score that a caller assigns to a requirement text against the graph. In this tutorial you will compute the confidence for a sample requirement text and see how the score is aggregated from the matched claims' coverage. The tutorial covers the tokenization algorithm and explains why

## Steps

Confidence is the score that a caller assigns to a requirement text against the graph. In this tutorial you will compute the confidence for a sample requirement text and see how the score is aggregated from the matched claims' coverage. The tutorial covers the tokenization algorithm and explains why confidence is not cached.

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
