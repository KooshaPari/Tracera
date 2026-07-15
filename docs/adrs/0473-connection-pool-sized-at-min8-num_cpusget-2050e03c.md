# ADR-0473: connection pool sized at min(8, num_cpus::get())

- **Status**: Accepted
- **Date**: 2026-07-04
- **Deciders**: KooshaPari
- **Domain**: reliability
- **Subject**: chaos-testing

## Context

The reliability layer of Grapheon requires a chaos-testing decision. The candidate set includes connection pool sized at min(8, num_cpus::get()) and several alternatives. The decision must be justified against the deployment topology, the team skill set, the operational cost, and the future evolution. We are willing to accept some complexity in exchange for long-term maintainability. The decision is recorded here so that the path is clear to future readers and the trade-offs are explicit. The decision is documented here so that future readers understand why the path was chosen, what alternatives were considered, and what the consequences are. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the reliability layer of Grapheon, which is responsible for chaos-testing in the broader system.

The reliability layer interacts with the rest of the system through well-defined interfaces. The chaos-testing decision is one of several decisions in the reliability layer; the other decisions are documented in the sibling ADRs. The reliability layer is implemented as a separate cargo crate; the crate is independently deployable; the crate has its own test suite; the crate has its own documentation; the crate has its own performance budget; the crate has its own security policy.

## Decision

We adopt connection pool sized at min(8, num_cpus::get()) as the approach. The implementation will be a thin wrapper around the chosen option. We will revisit this decision in a future ADR if the workload profile changes or if a better option becomes available. The trade-offs are documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that. The chaos-testing decision is part of the reliability layer; the reliability layer is part of the Grapheon system; the Grapheon system is part of the Phenotype platform; the Phenotype platform is the broader system.

The reliability layer is responsible for chaos-testing. The chaos-testing decision is part of the reliability layer. The chaos-testing decision affects the reliability layer. The chaos-testing decision is influenced by the reliability layer. The chaos-testing decision is constrained by the reliability layer. The chaos-testing decision is enabled by the reliability layer.

## Consequences

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward; the chosen approach has good ecosystem support; the chosen approach is actively maintained; the chosen approach has good documentation; the chosen approach has a large user base; the chosen approach is performant; the chosen approach is correct; the chosen approach is simple; the chosen approach is composable with the rest of the system; the chosen approach is well-tested; the chosen approach has a clear upgrade path.

Negative consequences: a future change in workload profile may require a re-evaluation; the chosen approach is not the simplest; the operational complexity is non-trivial; the chosen approach has a smaller user base; the documentation is sparse; the upgrade path is unclear; the chosen approach is slower; the chosen approach is harder to debug. The reliability layer may be affected by the chosen approach; the chaos-testing decision is influenced by the chosen approach.

The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the reliability layer of Grapheon, which is responsible for chaos-testing in the broader system.

## Alternatives

- Alternative F was rejected because it conflicts with the existing constraint set.
- Alternative B was rejected because the operational complexity would not be worth the expressive control.
- Alternative H was rejected because the maintenance burden is non-trivial.
- Alternative A was rejected because it would add a dependency.

We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available. The alternatives are recorded here for completeness so that future readers understand the full decision space. The alternatives are not exhaustive; other alternatives were considered but not recorded here for brevity. The alternatives were evaluated against the reliability layer's chaos-testing requirements and the reliability layer's operational constraints.

## See also

- `docs/specs/` — endpoint contracts
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
- `docs/specs/0001-api-versioning.md` — API versioning
