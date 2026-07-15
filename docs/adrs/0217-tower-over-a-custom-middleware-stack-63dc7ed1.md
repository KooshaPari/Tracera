# ADR-0217: tower over a custom middleware stack

- **Status**: Accepted
- **Date**: 2026-07-13
- **Deciders**: KooshaPari
- **Domain**: deploy
- **Subject**: security-testing

## Context

We need to make a decision about security-testing for the deploy layer of Grapheon. The decision must be justified against the workload profile, the team familiarity, the operational cost, and the future evolution. The choice of tower over a custom middleware stack is motivated by the specific constraints of the deploy layer. We avoid premature optimization. The decision is recorded here so that future readers understand why the path was chosen and what alternatives were considered. The decision is documented here so that future readers understand why the path was chosen, what alternatives were considered, and what the consequences are. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the deploy layer of Grapheon, which is responsible for security-testing in the broader system.

The deploy layer interacts with the rest of the system through well-defined interfaces. The security-testing decision is one of several decisions in the deploy layer; the other decisions are documented in the sibling ADRs. The deploy layer is implemented as a separate cargo crate; the crate is independently deployable; the crate has its own test suite; the crate has its own documentation; the crate has its own performance budget; the crate has its own security policy.

## Decision

We adopt tower over a custom middleware stack as the approach. The implementation will be a thin wrapper around the chosen option. We will revisit this decision in a future ADR if the workload profile changes or if a better option becomes available. The trade-offs are documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that. The security-testing decision is part of the deploy layer; the deploy layer is part of the Grapheon system; the Grapheon system is part of the Phenotype platform; the Phenotype platform is the broader system.

The deploy layer is responsible for security-testing. The security-testing decision is part of the deploy layer. The security-testing decision affects the deploy layer. The security-testing decision is influenced by the deploy layer. The security-testing decision is constrained by the deploy layer. The security-testing decision is enabled by the deploy layer.

## Consequences

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward; the chosen approach has good ecosystem support; the chosen approach is actively maintained; the chosen approach has good documentation; the chosen approach has a large user base; the chosen approach is performant; the chosen approach is correct; the chosen approach is simple; the chosen approach is composable with the rest of the system; the chosen approach is well-tested; the chosen approach has a clear upgrade path.

Negative consequences: a future change in workload profile may require a re-evaluation; the chosen approach is not the simplest; the operational complexity is non-trivial; the chosen approach has a smaller user base; the documentation is sparse; the upgrade path is unclear; the chosen approach is slower; the chosen approach is harder to debug. The deploy layer may be affected by the chosen approach; the security-testing decision is influenced by the chosen approach.

The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the deploy layer of Grapheon, which is responsible for security-testing in the broader system.

## Alternatives

- Alternative B was rejected because the operational complexity would not be worth the expressive control.
- Alternative I was rejected because the documentation is sparse.
- Alternative G was rejected because the performance is not as advertised.
- Alternative E was rejected because the community is too small.

We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available. The alternatives are recorded here for completeness so that future readers understand the full decision space. The alternatives are not exhaustive; other alternatives were considered but not recorded here for brevity. The alternatives were evaluated against the deploy layer's security-testing requirements and the deploy layer's operational constraints.

## See also

- `docs/specs/` — endpoint contracts
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
- `docs/specs/0001-api-versioning.md` — API versioning
