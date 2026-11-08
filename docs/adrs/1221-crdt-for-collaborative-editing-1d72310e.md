# ADR-1221: CRDT for collaborative editing

- **Status**: Accepted
- **Date**: 2026-07-02
- **Deciders**: <REDACTED>
- **Domain**: perf
- **Subject**: deduplication

## Context

We are choosing CRDT for collaborative editing for the perf layer. The decision is constrained by the choices already made in prior ADRs. The criteria are correctness, performance, operability, and team familiarity. We choose the option that best balances these criteria for our v1 needs. The deduplication trade-off is documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is documented here so that future readers understand why the path was chosen, what alternatives were considered, and what the consequences are. The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the perf layer of Grapheon, which is responsible for deduplication in the broader system.

The perf layer interacts with the rest of the system through well-defined interfaces. The deduplication decision is one of several decisions in the perf layer; the other decisions are documented in the sibling ADRs. The perf layer is implemented as a separate cargo crate; the crate is independently deployable; the crate has its own test suite; the crate has its own documentation; the crate has its own performance budget; the crate has its own security policy.

## Decision

We adopt CRDT for collaborative editing as the approach. The implementation will be a thin wrapper around the chosen option. We will revisit this decision in a future ADR if the workload profile changes or if a better option becomes available. The trade-offs are documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that. The deduplication decision is part of the perf layer; the perf layer is part of the Grapheon system; the Grapheon system is part of the Phenotype platform; the Phenotype platform is the broader system.

The perf layer is responsible for deduplication. The deduplication decision is part of the perf layer. The deduplication decision affects the perf layer. The deduplication decision is influenced by the perf layer. The deduplication decision is constrained by the perf layer. The deduplication decision is enabled by the perf layer.

## Consequences

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward; the chosen approach has good ecosystem support; the chosen approach is actively maintained; the chosen approach has good documentation; the chosen approach has a large user base; the chosen approach is performant; the chosen approach is correct; the chosen approach is simple; the chosen approach is composable with the rest of the system; the chosen approach is well-tested; the chosen approach has a clear upgrade path.

Negative consequences: a future change in workload profile may require a re-evaluation; the chosen approach is not the simplest; the operational complexity is non-trivial; the chosen approach has a smaller user base; the documentation is sparse; the upgrade path is unclear; the chosen approach is slower; the chosen approach is harder to debug. The perf layer may be affected by the chosen approach; the deduplication decision is influenced by the chosen approach.

The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the perf layer of Grapheon, which is responsible for deduplication in the broader system.

## Alternatives

- Alternative I was rejected because the documentation is sparse.
- Alternative B was rejected because the operational complexity would not be worth the expressive control.
- Alternative A was rejected because it would add a dependency.
- Alternative G was rejected because the performance is not as advertised.

We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available. The alternatives are recorded here for completeness so that future readers understand the full decision space. The alternatives are not exhaustive; other alternatives were considered but not recorded here for brevity. The alternatives were evaluated against the perf layer's deduplication requirements and the perf layer's operational constraints.

## See also

- `docs/specs/` — endpoint contracts
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
- `docs/specs/0001-api-versioning.md` — API versioning
