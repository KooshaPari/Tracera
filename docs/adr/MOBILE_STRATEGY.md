# ADR-001: Mobile Strategy

**Status:** Accepted (Draft)  
**Date:** 2026-07-07  
**Decision-Makers:** Grapheon maintainers  
**Pillar:** C11 (Distribution/Deploy), L117 (Mobile presence decision)  
**Audit Score Prior:** 0/3 (✗ Not started)  
**Target Score After:** 2/3 (~ Adequate)

---

## Context

Grapheon is a hexagonal trace-link matrix for agentic + LLM observability. It ships as:

- A **Rust core** (axum HTTP API server)
- A **Python SDK** (`tracertm` — hexagonal domain + adapters)
- A **web frontend** (React + Vite)
- An **Electron desktop app** (Electrobun)
- A **CLI** toolchain

The 100+ pillar audit (2026-07-07) scored C11 / L117 at **0/3**: there is no documented mobile strategy, no mobile-optimized UI, and no stated position on whether mobile is in or out of scope.

### Current delivery footprint

| Channel               | Status      | Notes                                                                                 |
| --------------------- | ----------- | ------------------------------------------------------------------------------------- |
| Web (responsive)      | Partial     | Dashboard CSS has a single `@media (max-width: 768px)` breakpoint. Not mobile-tested. |
| PWA manifest          | Missing     | No `manifest.json`, no service worker, no install prompt.                             |
| Desktop (Electron)    | ✅ Shipped  | Electron window targets macOS; not mobile-capable.                                    |
| Mobile app (native)   | Not started | No iOS/Android code or build infra.                                                   |
| Mobile-web (adaptive) | Not started | No touch-optimised UI, no viewport-aware layout.                                      |

### Drivers for a mobile decision

1. **On-call use case:** Operators need to check trace health, alert status, and recent fail rates from a phone.
2. **Consumption pattern:** The primary interaction with Grapheon is _read_ (view dashboards, inspect traces) rather than _write_ (configure, deploy). Read-heavy apps benefit significantly from mobile access.
3. **Ecosystem pressure:** Competing observability platforms (Datadog, Grafana, Sentry) all have mobile companion apps.
4. **Pillar audit compliance:** C11 requires a documented mobile position to move from 0/3 → 2/3.

---

## Options Considered

### Option 1: Mobile-web PWA (Recommended minimum)

Add a [Progressive Web App](https://web.dev/learn/pwa/) wrapper to the existing web frontend.

**Effort:** M (1-2 sprints)  
**L117 score:** 2/3

| Pro                                                 | Con                                                     |
| --------------------------------------------------- | ------------------------------------------------------- |
| Zero new codebase — extends existing React+Vite app | No offline-first architecture (requires service worker) |
| Ships via same CI/CD pipeline                       | Limited access to native APIs (push, biometrics)        |
| Installable from browser — no app store friction    | iOS Safari limits push notification reliability         |
| Can be added incrementally — no rewrite             |                                                         |

### Option 2: Native iOS + Android (Stretch goal)

Build two native apps (SwiftUI + Jetpack Compose) that consume the Grapheon API.

**Effort:** XL (3-6 months)  
**L117 score:** 3/3

| Pro                                                     | Con                                                               |
| ------------------------------------------------------- | ----------------------------------------------------------------- |
| Full native UX — gestures, transitions, platform idioms | Two new codebases to maintain                                     |
| Access to all device APIs (push, biometrics, widgets)   | Significant CI/CD investment (Fastlane, TestFlight, Play Console) |
| Offline-first with Core Data / Room                     | Requires dedicated mobile engineers                               |
| Best performance on low-end devices                     | App store review delays for urgent patches                        |

### Option 3: React Native (Compromise)

A shared TypeScript/React codebase that targets iOS + Android.

**Effort:** L (2-4 months)  
**L117 score:** 2/3

| Pro                                            | Con                                                    |
| ---------------------------------------------- | ------------------------------------------------------ |
| Share types and validation with web frontend   | React Native bridge adds complexity                    |
| Single codebase for both platforms             | Native-feel requires extra work (navigation, gestures) |
| Large ecosystem + community                    | Bundle size larger than native                         |
| Can share ~40% of web code (API client, types) | Ongoing cost to keep RN upgrades in sync               |

### Option 4: Deliberate Desktop-Only

Decide that Grapheon is intentionally a desktop-class tool and document this position.

**Effort:** S (1 day)  
**L117 score:** 1/3

| Pro                               | Con                             |
| --------------------------------- | ------------------------------- |
| Zero development cost             | Contradicts on-call use case    |
| Focuses engineering on core value | Misses mobile-consumption trend |
| Simplifies testing matrix         | Audit score limited to 1/3      |

---

## Decision

**Adopt a two-phase strategy:**

1. **Phase 1 (Q3 2026, PWA):** Convert the existing web frontend into an installable PWA. This is the minimum viable mobile presence and directly addresses the on-call read-only use case. Deliverables: `manifest.json`, service worker with static asset caching, touch-optimised dashboard layout, and viewport-aware responsive breakpoints.

2. **Phase 2 (Q4 2026, Feasibility study):** Evaluate whether native (iOS/Android) or React Native is warranted based on PWA adoption metrics, user feedback, and available engineering capacity. If adopt, build a thin native shell around the PWA first (wrapping `WKWebView` / `WebView`), then evaluate a full native rewrite.

**Rationale:**

- **Speed to value.** PWA can ship in 1-2 sprints with no new CI/CD pipeline. Native apps require provisioning profiles, app store accounts, and platform-specific build agents.
- **Risk reduction.** A PWA lets us validate demand before committing to a native codebase. If PWA engagement is low, the native investment is not justified.
- **Audit compliance.** Phase 1 moves L117 from 0/3 → 2/3, which meets the C11 target for this quarter.
- **Architectural fit.** Grapheon's web frontend is already a React SPA. PWA conversion is an additive change (manifest + service worker + responsive CSS) — no framework migration required.

---

## Consequences

### Positive

- Mobile access for on-call engineers within 2 sprints.
- Single frontend codebase to maintain during Phase 1.
- PWA installs bypass app store friction — ideal for internal/enterprise users.
- Service worker unlocks future offline capabilities.
- All API routes already exist — no backend changes needed for read-only mobile access.

### Negative

- PWA push notifications are unreliable on iOS (require APNs proxy or workaround).
- No access to platform-specific features (Face ID, widgets, share sheet) without a native wrapper.
- Service worker caching strategy must be carefully implemented to avoid stale data.
- Phase 2 (native) will require re-negotiating scope and resources.

### Neutral

- The desktop Electron app is unaffected by this decision.
- The Python SDK and Rust core remain platform-agnostic.
- The existing CLI toolchain is unchanged.

---

## Compliance Evidence

| Requirement            | Evidence                                                     |
| ---------------------- | ------------------------------------------------------------ |
| PWA manifest           | `frontend/apps/web/public/manifest.json`                     |
| Service worker         | `frontend/apps/web/public/service-worker.js`                 |
| Touch targets ≥ 44px   | CSS audit against `--t-space-*` tokens                       |
| Responsive breakpoints | `@media (max-width: 640px)` in component CSS                 |
| Lighthouse PWA audit   | CI gate: `lighthouse-ci --preset=pwa`                        |
| Offline fallback page  | `frontend/apps/web/src/offline.html`                         |
| iOS Safe Area support  | `viewport-fit=cover` meta tag + `env(safe-area-inset-*)` CSS |

---

## Related Documents

- [ADR Index](../governance/policy/adr_index.md)
- [100-Pillar Audit Report](../audit/100-PILLAR-AUDIT-REPORT.md) — C11 gaps
- [Deployment Guide](../04-guides/DEPLOYMENT_GUIDE.md) — existing delivery pipeline
- [Security Policy](../security/SECURITY.md) — threat model for mobile delivery

## Change History

| Date       | Change              | Author            |
| ---------- | ------------------- | ----------------- |
| 2026-07-07 | Initial ADR drafted | Audit remediation |
