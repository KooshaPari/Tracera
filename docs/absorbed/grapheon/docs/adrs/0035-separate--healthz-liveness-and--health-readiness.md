# ADR-0035: Separate /healthz (liveness) and /health (readiness)

- **Status**: Accepted
- **Date**: 2026-06-15
- **Deciders**: <REDACTED>

## Context

The decision is constrained by the choices already made in prior ADRs. We are choosing between two candidates. The criteria are correctness, performance, operability, and team familiarity. We choose the option that best balances these criteria for our v1 needs. The decision is recorded here so that the rationale is preserved.

The decision is constrained by the choices already made in prior ADRs. We are choosing between two candidates. The criteria are correctness, performance, operability, and team familiarity. We choose the option that best balances these criteria for our v1 needs. The decision is recorded here so that the rationale is preserved. The decision is documented here so that future readers understand why the path was chosen, what alternatives were considered, and what the consequences are. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves.

## Decision

The decision is: Separate /healthz (liveness) and /health (readiness). The implementation will be a thin wrapper around the chosen option. We will revisit this decision in a future ADR if the workload profile changes or if a better option becomes available. The trade-offs are documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that.

## Consequences

Positive consequences: the chosen approach has good ecosystem support; the documentation is mature; the community is large. Negative consequences: the chosen approach is not the simplest; the operational complexity is non-trivial. The decision is reversible only with non-trivial engineering effort, and we accept that.

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward. Negative consequences: a future change in workload profile may require a re-evaluation. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves.

## Alternatives

Per-feature alternatives were rejected as over-engineered. Per-backend alternatives were rejected because the workload is not a bottleneck yet. We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available.

We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available. The alternatives are recorded here for completeness so that future readers understand the full decision space. The alternatives are not exhaustive; other alternatives were considered but not recorded here for brevity.

## See also

- `docs/specs/` — endpoint contracts
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
