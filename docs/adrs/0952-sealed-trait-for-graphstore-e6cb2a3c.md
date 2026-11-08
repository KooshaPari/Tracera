# ADR-0952: sealed trait for GraphStore

- **Status**: Accepted
- **Date**: 2026-07-02
- **Deciders**: <REDACTED>
- **Domain**: swagger
- **Subject**: hard-deletes

## Context

The swagger layer of Grapheon requires a hard-deletes decision. The candidate set includes sealed trait for GraphStore and several alternatives. The decision must be justified against the deployment topology, the team skill set, the operational cost, and the future evolution. We are willing to accept some complexity in exchange for long-term maintainability. The decision is recorded here so that the path is clear to future readers and the trade-offs are explicit. The decision is documented here so that future readers understand why the path was chosen, what alternatives were considered, and what the consequences are. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the swagger layer of Grapheon, which is responsible for hard-deletes in the broader system.

The swagger layer interacts with the rest of the system through well-defined interfaces. The hard-deletes decision is one of several decisions in the swagger layer; the other decisions are documented in the sibling ADRs. The swagger layer is implemented as a separate cargo crate; the crate is independently deployable; the crate has its own test suite; the crate has its own documentation; the crate has its own performance budget; the crate has its own security policy.

## Decision

We adopt sealed trait for GraphStore as the approach. The implementation will be a thin wrapper around the chosen option. We will revisit this decision in a future ADR if the workload profile changes or if a better option becomes available. The trade-offs are documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that. The hard-deletes decision is part of the swagger layer; the swagger layer is part of the Grapheon system; the Grapheon system is part of the Phenotype platform; the Phenotype platform is the broader system.

The swagger layer is responsible for hard-deletes. The hard-deletes decision is part of the swagger layer. The hard-deletes decision affects the swagger layer. The hard-deletes decision is influenced by the swagger layer. The hard-deletes decision is constrained by the swagger layer. The hard-deletes decision is enabled by the swagger layer.

## Consequences

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward; the chosen approach has good ecosystem support; the chosen approach is actively maintained; the chosen approach has good documentation; the chosen approach has a large user base; the chosen approach is performant; the chosen approach is correct; the chosen approach is simple; the chosen approach is composable with the rest of the system; the chosen approach is well-tested; the chosen approach has a clear upgrade path.

Negative consequences: a future change in workload profile may require a re-evaluation; the chosen approach is not the simplest; the operational complexity is non-trivial; the chosen approach has a smaller user base; the documentation is sparse; the upgrade path is unclear; the chosen approach is slower; the chosen approach is harder to debug. The swagger layer may be affected by the chosen approach; the hard-deletes decision is influenced by the chosen approach.

The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the swagger layer of Grapheon, which is responsible for hard-deletes in the broader system.

## Alternatives

- Alternative H was rejected because the maintenance burden is non-trivial.
- Alternative B was rejected because the operational complexity would not be worth the expressive control.
- Alternative C was rejected because the data model is not a good fit.
- Alternative A was rejected because it would add a dependency.

We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available. The alternatives are recorded here for completeness so that future readers understand the full decision space. The alternatives are not exhaustive; other alternatives were considered but not recorded here for brevity. The alternatives were evaluated against the swagger layer's hard-deletes requirements and the swagger layer's operational constraints.

## See also

- `docs/specs/` — endpoint contracts
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
- `docs/specs/0001-api-versioning.md` — API versioning
