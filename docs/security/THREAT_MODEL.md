# Grapheon Threat Model

**Document**: `docs/security/THREAT_MODEL.md`
**Status**: Living document — update as architecture evolves
**Audit ref**: C04 / C06 gaps (Security / Supply Chain)
**Review cadence**: Quarterly, or upon significant architecture change

---

## 1. Scope

This threat model covers the Grapheon system: a hexagonal trace-link matrix for
Agentic + LLM observability. The system comprises:

- **Grapheon Server** (Rust/Axum) — HTTP API, SQLite/Postgres persistence
- **Grapheon MCP** (Rust) — stdio MCP server for IDE integration
- **Grapheon Edge** (Rust/WebAssembly) — Cloudflare Worker edge API
- **Python SDK** (`tracertm`) — client library for programmatic access
- **Frontend** (React/Electrobun) — web dashboard + desktop application
- **Infrastructure** — Docker, CI/CD (GitHub Actions), Vercel deployment

---

## 2. Assets

| Asset ID | Asset                                   | Sensitivity | Storage Location                                | Description                                                                                    |
| -------- | --------------------------------------- | ----------- | ----------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| A-01     | **Trace data** (spans, links, metadata) | Medium      | SQLite/Postgres (`traces`, `spans` tables)      | Observability data linking agent actions to code paths. Could reveal internal system behavior. |
| A-02     | **Coverage matrices / evidence**        | Medium      | SQLite/Postgres (`coverage`, `evidence` tables) | Mapping between requirements and test coverage. Business-sensitive but not PII.                |
| A-03     | **API keys & tokens**                   | High        | Environment variables, secrets manager          | JWT secrets, service account tokens, database credentials.                                     |
| A-04     | **User configuration**                  | Low         | SQLite/Postgres, local filesystem               | User preferences, filter configs, display settings.                                            |
| A-05     | **Database contents** (aggregated)      | Medium      | SQLite/Postgres                                 | All persisted data including trace links and coverage matrices.                                |
| A-06     | **CI/CD credentials**                   | Critical    | GitHub Secrets, not in repo                     | CARGO_REGISTRY_TOKEN, VERCEL_TOKEN, deploy keys.                                               |

---

## 3. Trust Boundaries

```
┌─────────────────────────────────────────────────────────────────┐
│                        External Network                          │
│                                                                  │
│  ┌──────────┐     ┌──────────────┐     ┌──────────────────┐     │
│  │  CLI /    │────▶│  Grapheon     │────▶│  Database         │     │
│  │  SDK      │ HTTP│  Server      │ SQL │  (SQLite/Postgres)│     │
│  │  (User)   │◀────│  (Rust)      │◀────│                   │     │
│  └──────────┘     └──────┬───────┘     └──────────────────┘     │
│                          │                                       │
│  ┌──────────┐     ┌──────▼───────┐                              │
│  │  MCP      │────▶│  Grapheon     │                              │
│  │  Client   │stdio│  MCP Server  │                              │
│  │  (IDE)    │◀────│  (Rust)      │                              │
│  └──────────┘     └──────────────┘                              │
│                                                                  │
│  ┌──────────┐     ┌──────────────┐     ┌──────────────────┐     │
│  │  Browser  │────▶│  Frontend    │────▶│  Vercel /        │     │
│  │  (User)   │ HTTP│  (React)     │     │  Cloudflare      │     │
│  └──────────┘     └──────────────┘     └──────────────────┘     │
└─────────────────────────────────────────────────────────────────┘
```

### Boundary 1: Client ↔ Server (HTTP/gRPC)

- **Protocol**: HTTPS (TLS 1.3 minimum)
- **Auth**: JWT bearer tokens (symmetric or asymmetric)
- **Data in transit**: Encrypted

### Boundary 2: Server ↔ Database

- **Protocol**: PostgreSQL wire protocol (TLS) or SQLite local file
- **Auth**: Database user/password or local Unix socket
- **Data at rest**: Application-level encryption for sensitive fields

### Boundary 3: MCP Client ↔ MCP Server

- **Protocol**: stdio (local process)
- **Auth**: Process ownership (local machine trust)
- **Data in transit**: Local IPC only

### Boundary 4: CI/CD Pipeline ↔ External Registries

- **Protocol**: HTTPS
- **Auth**: Short-lived OIDC tokens, GitHub Secrets
- **Scope**: crates.io, npm registry, Docker Hub, GitHub Packages

---

## 4. Threat Actors

| Actor                                            | Motivation                            | Access Level               | Capability                                                                  |
| ------------------------------------------------ | ------------------------------------- | -------------------------- | --------------------------------------------------------------------------- |
| **TA-01**: External attacker (unauthenticated)   | Data exfiltration, service disruption | None (network-level)       | Can scan endpoints, send malformed requests, attempt to enumerate routes    |
| **TA-02**: External attacker (with stolen token) | Impersonation, privilege escalation   | Token-scoped               | Can make authenticated requests within token scope                          |
| **TA-03**: Malicious insider (developer)         | Data theft, backdoor insertion        | Code + infrastructure      | Can introduce supply-chain attacks via dependencies or CI                   |
| **TA-04**: Malicious dependency                  | RCE, data exfiltration                | Process-level              | Can execute in build or runtime context via compromised upstream crate      |
| **TA-05**: Tenant/User escalation                | Access other tenants' data            | Authenticated (one tenant) | Can attempt to read other tenants' traces or matrices (multi-tenant future) |
| **TA-06**: Compromised CI runner                 | Credential theft, artifact tampering  | CI job scope               | Can access environment secrets, modify build artifacts                      |

---

## 5. Threat Scenarios & Abuse Cases

### T-01: Token forgery / replay

| Field          | Value                                                            |
| -------------- | ---------------------------------------------------------------- |
| **STRIDE**     | Spoofing                                                         |
| **Actor**      | TA-01, TA-02                                                     |
| **Attack**     | Forge a JWT with manipulated claims, or replay a captured token. |
| **Impact**     | Unauthorized access to all API endpoints, data exfiltration.     |
| **Likelihood** | Medium                                                           |
| **Severity**   | Critical                                                         |

### T-02: Injection (SQL / NoSQL / command)

| Field          | Value                                                                |
| -------------- | -------------------------------------------------------------------- |
| **STRIDE**     | Tampering                                                            |
| **Actor**      | TA-01, TA-02                                                         |
| **Attack**     | Inject malformed input through API parameters to manipulate queries. |
| **Impact**     | Data corruption, unauthorized read/write to database.                |
| **Likelihood** | Low (sqlx uses parameterized queries by design)                      |
| **Severity**   | High                                                                 |

### T-03: Supply-chain compromise

| Field          | Value                                                                                                |
| -------------- | ---------------------------------------------------------------------------------------------------- |
| **STRIDE**     | Tampering, Elevation of Privilege                                                                    |
| **Actor**      | TA-03, TA-04, TA-06                                                                                  |
| **Attack**     | Compromised upstream dependency (Rust crate, npm package, Docker base image) injects malicious code. |
| **Impact**     | Full compromise of build or runtime environment.                                                     |
| **Likelihood** | Low (per-event), High (over time — 100+ transitive deps)                                             |
| **Severity**   | Critical                                                                                             |

### T-04: Secret exposure in source / CI logs

| Field          | Value                                                                                               |
| -------------- | --------------------------------------------------------------------------------------------------- |
| **STRIDE**     | Information Disclosure                                                                              |
| **Actor**      | TA-03, TA-06                                                                                        |
| **Attack**     | Credential accidentally committed to git, leaked in CI log output, or exposed via environment dump. |
| **Impact**     | Escalation to full infrastructure access.                                                           |
| **Likelihood** | Medium                                                                                              |
| **Severity**   | Critical                                                                                            |

### T-05: Denial of service (API abuse)

| Field          | Value                                                                 |
| -------------- | --------------------------------------------------------------------- |
| **STRIDE**     | Denial of Service                                                     |
| **Actor**      | TA-01                                                                 |
| **Attack**     | Flood API with large payloads, complex queries, or high request rate. |
| **Impact**     | Service degradation or outage for legitimate users.                   |
| **Likelihood** | High                                                                  |
| **Severity**   | High                                                                  |

### T-06: Data exfiltration via MCP server

| Field          | Value                                                                                                       |
| -------------- | ----------------------------------------------------------------------------------------------------------- |
| **STRIDE**     | Information Disclosure                                                                                      |
| **Actor**      | TA-01 (local attacker with process access)                                                                  |
| **Attack**     | MCP server communicates via stdio — if another process on the machine reads the pipe, trace data is leaked. |
| **Impact**     | Exposure of internal trace data, coverage intelligence.                                                     |
| **Likelihood** | Low (requires local access)                                                                                 |
| **Severity**   | Medium                                                                                                      |

### T-07: Build / artifact tampering

| Field          | Value                                                                                                           |
| -------------- | --------------------------------------------------------------------------------------------------------------- |
| **STRIDE**     | Tampering                                                                                                       |
| **Actor**      | TA-03, TA-06                                                                                                    |
| **Attack**     | Modify CI pipeline to insert backdoor into release artifacts, or replace published crate with trojaned version. |
| **Impact**     | Supply-chain attack on downstream consumers.                                                                    |
| **Likelihood** | Low                                                                                                             |
| **Severity**   | Critical                                                                                                        |

### T-08: Unauthorized tenant cross-access

| Field          | Value                                                                        |
| -------------- | ---------------------------------------------------------------------------- |
| **STRIDE**     | Information Disclosure, Elevation of Privilege                               |
| **Actor**      | TA-05                                                                        |
| **Attack**     | Manipulate tenant/session identifiers to access another tenant's trace data. |
| **Impact**     | Cross-tenant data breach.                                                    |
| **Likelihood** | Low (multi-tenant not yet implemented)                                       |
| **Severity**   | High                                                                         |

---

## 6. Mitigations

### 6.1 Token & Authentication

| Threat           | Mitigation                                                                                                                                                                                                                                                                                                                                                                                                                                                             | Status         | Evidence                                                                                                                                    |
| ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| T-01 (forgery)   | Grapheon Server (Rust/Axum) requires a configured-secret bearer token on every application route, compared in constant time; only health probes and `/api/v1/csrf-token` are exempt. JWT validation with `sub`/`exp` enforcement lives in the separate `tracera-workos` crate. The Python API defaults to `verify_signature=False` (`src/tracertm/api/deps.py:132`) and verifies signatures only when `TRACERA_JWT_SECRET` is set to a non-empty value (`deps.py:137`) | 🔄 Partial     | `crates/tracera-server/src/auth.rs` (bearer middleware), `crates/tracera-workos/src/auth.rs`, `src/tracertm/api/deps.py:132`, `SECURITY.md` |
| T-01 (replay)    | Short token lifetimes; plan: token revocation list                                                                                                                                                                                                                                                                                                                                                                                                                     | 🔄 Phase 2     | `SECURITY.md`                                                                                                                               |
| T-02 (injection) | Parameterized queries via sqlx; typed request models via serde                                                                                                                                                                                                                                                                                                                                                                                                         | ✅ Implemented | sqlx macros, serde validation                                                                                                               |

### 6.2 Input Validation

| Threat           | Mitigation                                                               | Status         | Evidence                           |
| ---------------- | ------------------------------------------------------------------------ | -------------- | ---------------------------------- |
| T-02 (injection) | Request body size cap via `Content-Length`; path/query length limits     | ✅ Implemented | `ApiAuthzMiddleware`               |
| T-05 (DoS)       | Request shape guardrails; plan: rate limiting + Redis adapter            | 🔄 Phase 2     | `SECURITY.md § Rate-limiting plan` |
| T-05 (DoS)       | Plan: per-route counters, 429 with `Retry-After`, abuse simulation tests | 🔄 Phase 3     | `SECURITY.md § Rate-limiting plan` |

### 6.3 Supply Chain

| Threat            | Mitigation                                                                                                                                                                                                                                | Status         | Evidence                                                             |
| ----------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------- | -------------------------------------------------------------------- |
| T-03 (dependency) | **Dependabot** for automated dependency updates (cargo, npm, pip, Docker, Actions)                                                                                                                                                        | ✅ Phase 0     | `.github/dependabot.yml`                                             |
| T-03 (dependency) | **cargo-deny** for license scanning, advisory checking, duplicate crate detection                                                                                                                                                         | ✅ Phase 1     | `deny.toml`                                                          |
| T-03 (dependency) | **SBOM generation** (CycloneDX) on release and weekly cadence                                                                                                                                                                             | ✅ Phase 1     | `.github/workflows/sbom.yml`                                         |
| T-03 (dependency) | **CodeQL** analysis on pull requests (GitHub default CodeQL setup)                                                                                                                                                                        | ✅ Implemented | `.github/workflows/codeql.yml` (default setup)                       |
| T-04 (secrets)    | trufflehog secret scanning in CI                                                                                                                                                                                                          | ✅ Implemented | Audit report confirms L38 score 3/3                                  |
| T-07 (build)      | CI pinning is **mixed**: most `uses:` refs are SHA-pinned (95 refs; 11 fully SHA-pinned workflow files, e.g. `ci.yml` 36 SHA/0 tags), but release/deploy/nightly workflows still use movable tags (73 refs such as `actions/checkout@v4`) | 🔄 Partial     | 95 SHA-pinned refs, 11 fully-SHA workflow files; 73 movable-tag refs |
| T-07 (build)      | Plan: signed commits (GPG/DCO)                                                                                                                                                                                                            | 🔄 Phase 2     | Audit L34 gap                                                        |

### 6.4 Network & Transport

| Threat          | Mitigation                                                                  | Status       | Evidence                              |
| --------------- | --------------------------------------------------------------------------- | ------------ | ------------------------------------- |
| T-01 (wiretap)  | TLS 1.3 for all HTTP endpoints                                              | ✅ Standard  | Deployed behind TLS-terminating proxy |
| T-06 (MCP leak) | MCP is local stdio only — no network exposure; local process trust boundary | ✅ By design | `grapheon-mcp` is stdio server        |

### 6.5 Monitoring & Detection

| Threat     | Mitigation                                                | Status         | Evidence       |
| ---------- | --------------------------------------------------------- | -------------- | -------------- |
| T-05 (DoS) | Health endpoints (`/health`, `/ready`) with CI smoke test | ✅ Implemented | `nightly.yml`  |
| T-05 (DoS) | Plan: OTel metrics, structured logging, alert routing     | 🔄 Phase 2     | Audit C05 gaps |

---

## 7. Risk Register

| ID   | Threat                     | Likelihood | Severity | Risk     | Mitigation Priority |
| ---- | -------------------------- | ---------- | -------- | -------- | ------------------- |
| T-01 | Token forgery / replay     | Medium     | Critical | **High** | P0                  |
| T-03 | Supply-chain compromise    | Low        | Critical | **High** | P0                  |
| T-04 | Secret exposure            | Medium     | Critical | **High** | P0                  |
| T-07 | Build / artifact tampering | Low        | Critical | **High** | P1                  |
| T-05 | Denial of service          | High       | High     | **High** | P1                  |
| T-02 | Injection                  | Low        | High     | Medium   | P2                  |
| T-08 | Cross-tenant access        | Low        | High     | Medium   | P2 (future)         |
| T-06 | MCP data leak              | Low        | Medium   | Low      | P3                  |

**Risk = Likelihood × Severity** (qualitative).

---

## 8. Assumptions & Out-of-Scope

1. **Physical security**: The deployment environment (cloud provider, on-prem server room) is assumed to have adequate physical access controls.
2. **OS security**: The host OS is assumed to be patched and hardened by platform teams.
3. **Network segmentation**: The database is assumed to be on an isolated network segment, not directly accessible from the public internet.
4. **Developer workstation security**: Developers are responsible for securing their local machines (full-disk encryption, screen lock, etc.).
5. **Anti-automation**: CAPTCHA or similar anti-bot measures are out of scope for the API tier (handled at the reverse proxy / WAF layer).
6. **Cryptographic module validation**: FIPS 140-2/3 validation is not required for current threat profile.

---

## 9. Review Log

| Date       | Reviewer | Changes                                                      |
| ---------- | -------- | ------------------------------------------------------------ |
| 2026-07-07 | Initial  | Created per C04/C06 audit findings; covers v0.1 architecture |
| —          | —        | Next review due: 2026-10-07 or upon arch change              |
