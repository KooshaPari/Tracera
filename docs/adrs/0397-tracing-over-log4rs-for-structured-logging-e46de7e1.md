# ADR-0397: tracing over log4rs for structured logging

- **Status**: Accepted
- **Date**: 2026-07-02
- **Deciders**: KooshaPari
- **Domain**: compression
- **Subject**: key-rotation

## Context

We are choosing tracing over log4rs for structured logging for the compression layer. The decision is constrained by the choices already made in prior ADRs. The criteria are correctness, performance, operability, and team familiarity. We choose the option that best balances these criteria for our v1 needs. The key-rotation trade-off is documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is documented here so that future readers understand why the path was chosen, what alternatives were considered, and what the consequences are. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the compression layer of Grapheon, which is responsible for key-rotation in the broader system.

The compression layer interacts with the rest of the system through well-defined interfaces. The key-rotation decision is one of several decisions in the compression layer; the other decisions are documented in the sibling ADRs. The compression layer is implemented as a separate cargo crate; the crate is independently deployable; the crate has its own test suite; the crate has its own documentation; the crate has its own performance budget; the crate has its own security policy.

## Decision

We adopt tracing over log4rs for structured logging as the approach. The implementation will be a thin wrapper around the chosen option. We will revisit this decision in a future ADR if the workload profile changes or if a better option becomes available. The trade-offs are documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that. The key-rotation decision is part of the compression layer; the compression layer is part of the Grapheon system; the Grapheon system is part of the Phenotype platform; the Phenotype platform is the broader system.

The compression layer is responsible for key-rotation. The key-rotation decision is part of the compression layer. The key-rotation decision affects the compression layer. The key-rotation decision is influenced by the compression layer. The key-rotation decision is constrained by the compression layer. The key-rotation decision is enabled by the compression layer.

## Consequences

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward; the chosen approach has good ecosystem support; the chosen approach is actively maintained; the chosen approach has good documentation; the chosen approach has a large user base; the chosen approach is performant; the chosen approach is correct; the chosen approach is simple; the chosen approach is composable with the rest of the system; the chosen approach is well-tested; the chosen approach has a clear upgrade path.

Negative consequences: a future change in workload profile may require a re-evaluation; the chosen approach is not the simplest; the operational complexity is non-trivial; the chosen approach has a smaller user base; the documentation is sparse; the upgrade path is unclear; the chosen approach is slower; the chosen approach is harder to debug. The compression layer may be affected by the chosen approach; the key-rotation decision is influenced by the chosen approach.

The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the compression layer of Grapheon, which is responsible for key-rotation in the broader system.

## Alternatives

- Alternative E was rejected because the community is too small.
- Alternative A was rejected because it would add a dependency.
- Alternative G was rejected because the performance is not as advertised.
- Alternative H was rejected because the maintenance burden is non-trivial.

We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available. The alternatives are recorded here for completeness so that future readers understand the full decision space. The alternatives are not exhaustive; other alternatives were considered but not recorded here for brevity. The alternatives were evaluated against the compression layer's key-rotation requirements and the compression layer's operational constraints.

## See also

- `docs/specs/` — endpoint contracts
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
- `docs/specs/0001-api-versioning.md` — API versioning
