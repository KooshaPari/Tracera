# ADR-8189: Apache Doris for circuit-breaking in the golden-signal layer

- **Status**: Accepted
- **Date**: 2026-07-03
- **Deciders**: KooshaPari
- **Domain**: golden-signal
- **Subject**: circuit-breaking

## Context

Concern 20: We are deciding on observability for a specific subsystem. The golden-signal layer of Grapheon requires a circuit-breaking decision. The candidate set includes Apache Doris and several alternatives. The decision must be justified against the workload profile, the team familiarity, the operational cost, and the future evolution. We avoid premature optimization. The decision is recorded here so that future readers understand why the path was chosen and what alternatives were considered. We accept that the decision may need to be revisited in the future if the workload or the team changes.

The golden-signal layer interacts with the rest of the system through well-defined interfaces. The circuit-breaking decision is one of several decisions in the golden-signal layer; the other decisions are documented in the sibling ADRs. The golden-signal layer is implemented as a separate cargo crate; the crate is independently deployable; the crate has its own test suite; the crate has its own documentation; the crate has its own performance budget; the crate has its own security policy. The decision affects the circuit-breaking trade-off in the golden-signal layer.

The trade-off matrix we considered: (1) operational simplicity vs feature completeness, (2) ecosystem maturity vs cutting-edge capability, (3) license permissiveness vs community support, (4) maintenance burden vs performance ceiling, (5) migration cost vs long-term fitness. Each candidate Apache Doris was scored on each axis. The scores were aggregated with weighted sum. The decision below reflects the aggregated score.

The golden-signal layer's circuit-breaking contract is: (a) the interface is stable across the crate boundary, (b) the implementation is swappable without API changes, (c) the failure modes are documented and tested, (d) the observability surface is documented and exported. The chosen Apache Doris satisfies (a)-(d) above. The alternative candidates were rejected for failing one or more of (a)-(d).

## Decision

We adopt Apache Doris as the approach for circuit-breaking in the golden-signal layer. The implementation will be a thin wrapper around the chosen option. We will revisit this decision in a future ADR if the workload profile changes or if a better option becomes available. The trade-offs are documented in the consequences section. The decision is reversible only with non-trivial engineering effort, and we accept that.

The golden-signal layer is responsible for circuit-breaking. The circuit-breaking decision is part of the golden-signal layer. The circuit-breaking decision affects the golden-signal layer. The circuit-breaking decision is influenced by the golden-signal layer. The circuit-breaking decision is constrained by the golden-signal layer. The circuit-breaking decision is enabled by the golden-signal layer.

The decision was made by weighing: (1) the operational cost of running Apache Doris in production, (2) the team's familiarity with Apache Doris, (3) the documentation quality of Apache Doris, (4) the community size and activity around Apache Doris, (5) the upgrade path of Apache Doris over the next 24 months, (6) the security posture of Apache Doris, (7) the performance characteristics of Apache Doris under our workload, (8) the licensing of Apache Doris, (9) the integration cost of Apache Doris with the rest of the Grapheon stack, (10) the lock-in risk of Apache Doris.

## Consequences

Positive consequences: the chosen approach is well-understood; the team has operational familiarity; the deployment model is straightforward; the chosen approach has good ecosystem support; the chosen approach is actively maintained; the chosen approach has good documentation; the chosen approach has a large user base; the chosen approach is performant; the chosen approach is correct; the chosen approach is simple; the chosen approach is composable with the rest of the system; the chosen approach is well-tested; the chosen approach has a clear upgrade path; the chosen approach enables incremental migration; the chosen approach supports the team's existing skills; the chosen approach aligns with the overall Grapheon architecture.

Negative consequences: a future change in workload profile may require a re-evaluation; the chosen approach is not the simplest; the operational complexity is non-trivial; the chosen approach has a smaller user base; the documentation is sparse; the upgrade path is unclear; the chosen approach is slower; the chosen approach is harder to debug; the chosen approach has known bugs; the chosen approach has a steeper learning curve; the chosen approach has more dependencies; the chosen approach has license restrictions; the chosen approach has limited community support.

The decision is reversible only with non-trivial engineering effort, and we accept that. The decision is also subject to future ADRs that may supersede it as the workload profile evolves. The decision is part of the golden-signal layer of Grapheon, which is responsible for circuit-breaking in the broader system.

Operational consequences: we need to provision Apache Doris in staging; we need to provision Apache Doris in production; we need to monitor Apache Doris; we need to alert on Apache Doris failures; we need to document Apache Doris runbooks; we need to test Apache Doris failures; we need to backup Apache Doris state; we need to restore Apache Doris from backup; we need to upgrade Apache Doris; we need to scale Apache Doris; we need to secure Apache Doris; we need to audit Apache Doris.

## Alternatives

- Alternative A was rejected because it would add a dependency that we cannot audit.
- Alternative B was rejected because the operational complexity would not be worth the expressive control.
- Alternative C was rejected because the data model is not a good fit for the golden-signal layer's circuit-breaking semantics.
- Alternative D was rejected because the team is not familiar with it and the ramp-up cost is too high.
- Alternative E was rejected because the community is too small and the long-term maintenance risk is too high.
- Alternative F was rejected because it conflicts with the existing constraint set documented in sibling ADRs.
- Alternative G was rejected because the performance is not as advertised in the official benchmarks.
- Alternative H was rejected because the maintenance burden is non-trivial and the team's bandwidth is limited.
- Alternative I was rejected because the documentation is sparse and the onboarding cost is too high.
- Alternative J was rejected because the upgrade path is unclear and the long-term risk is too high.

We will revisit these alternatives in a future ADR if the workload profile changes or if a better option becomes available. The alternatives are recorded here for completeness so that future readers understand the full decision space. The alternatives are not exhaustive; other alternatives were considered but not recorded here for brevity. The alternatives were evaluated against the golden-signal layer's circuit-breaking requirements and the golden-signal layer's operational constraints.

## See also

- `docs/specs/` — endpoint contracts
- `docs/journeys/` — user-flow walkthroughs
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
- `../PHENOTYPE_DOGFOOD_COMPLIANCE_AUDIT.md` — cross-project scorecard
- `docs/specs/0001-api-versioning.md` — API versioning
