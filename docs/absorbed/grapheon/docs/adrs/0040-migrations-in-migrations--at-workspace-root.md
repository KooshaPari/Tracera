# ADR-0040: Migrations in migrations/ at workspace root

- **Status**: Accepted
- **Date**: 2026-06-15
- **Deciders**: <REDACTED>

## Context

We need to choose between several candidates. The decision must be justified against the workload profile, the team familiarity, the maintenance cost, and the future evolution. We are willing to accept some complexity in exchange for long-term maintainability. The decision is recorded here so that the path is clear to future readers and the trade-offs are explicit.

We need to choose between several candidates. The decision must be justified against the workload profile, the team familiarity, the maintenance cost, and the future evolution. We are willing to accept some complexity in exchange for long-term maintainability. The decision is recorded here so that the path is clear to future readers and the trade-offs are explicit. The decision is documented here so that future readers understand why the path was chosen, what alternatives were considered, and what the consequences are. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves.

## Decision

We adopt `Migrations` as the approach. The implementation will be a thin wrapper around the chosen option. We will revisit this decision in a future ADR if the workload profile changes or if a better option becomes available. The trade-offs are documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that.

## Consequences

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward. Negative consequences: a future change in workload profile may require a re-evaluation. The decision is reversible only with non-trivial engineering effort, and we accept that.

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward. Negative consequences: a future change in workload profile may require a re-evaluation. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves.

## Alternatives

Alternative A was rejected because it would add a dependency. Alternative B was rejected because the operational complexity would not be worth the expressive control. Alternative C was rejected because the data model is not a good fit. We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available.

We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available. The alternatives are recorded here for completeness so that future readers understand the full decision space. The alternatives are not exhaustive; other alternatives were considered but not recorded here for brevity.

## See also

- `docs/specs/` — endpoint contracts
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
