# Grapheon User Journeys

This document describes the primary user journeys through the Grapheon system. Each journey covers: goal, actors, preconditions, steps, success criteria, and failure modes.

---

## Journey 1: Agent Observability — Trace-Link Capture

Captures structured trace-links from agentic and LLM workflows as they execute, building a persistent audit ledger.

| Attribute            | Detail                                                                                                                          |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| **Goal**             | Automatically record trace-links between requirements, implementation artifacts, tests, and evidence during agent/LLM execution |
| **Primary Actor**    | AI Agent / LLM Workflow (non-human, e.g. Codex, Forge, Claude Code)                                                             |
| **Secondary Actors** | Developer (configures observability), Grapheon Server (persists trace-links)                                                    |
| **Preconditions**    | Grapheon server running (`grapheon-server`); agent configured with API endpoint and credentials; database initialized           |

### Steps

1. **Agent executes a workflow** — e.g., Codex implements a feature, generating source files, tests, and documentation.
2. **Agent emits telemetry** — the agent's runtime calls `POST /api/v1/evidence` with structured trace-link data (source artifact, target artifact, relationship type, confidence score).
3. **Grapheon ingests evidence** — the server validates the payload (serde), checks auth, and stores it via the `Store` trait (SQLite or Postgres).
4. **Grapheon updates coverage state** — the server may recompute coverage metrics for the affected artifact pair.
5. **Agent completes** — the agent receives a `201 Created` response with the evidence ID.

### Success Criteria

- Evidence item is persisted and queryable via `GET /api/v1/evidence`
- Coverage matrix reflects the new trace-link (`POST /api/v1/coverage-matrix`)
- The trace-link appears in forward/reverse trace queries (`/api/v1/trace/forward/:id`, `/api/v1/trace/reverse/:id`)

### Failure Modes

| Failure                | Impact                           | Mitigation                                            |
| ---------------------- | -------------------------------- | ----------------------------------------------------- |
| Server unreachable     | Evidence lost for that execution | Agent retries with backoff; buffer evidence in-memory |
| Invalid payload shape  | 400 Bad Request                  | Agent validates payload before sending                |
| Auth failure           | 401 Unauthorized                 | Rotate credentials; configure JWT properly            |
| Database write failure | 500 Internal Server Error        | Server logs error; operator monitors health endpoint  |

---

## Journey 2: Trace Viewing and Analysis

A developer or auditor explores the trace-link graph to understand coverage, impact, and gaps.

| Attribute            | Detail                                                                                        |
| -------------------- | --------------------------------------------------------------------------------------------- |
| **Goal**             | Browse, query, and analyze trace-links between artifacts to assess coverage and identify gaps |
| **Primary Actor**    | Developer / QA Engineer / Auditor                                                             |
| **Secondary Actors** | Grapheon Server (serves data), Dashboard UI (visualizes)                                      |
| **Preconditions**    | Trace-links have been ingested; server is running                                             |

### Steps

1. **User navigates to the Dashboard** — opens the Grapheon web UI (or desktop app) at the configured URL.
2. **Dashboard loads** — fetches `GET /health` (server status), `GET /sdlc-pm/sprints` (active sprints), `GET /org-intel/teams` (team listing).
3. **User views evidence** — navigates to evidence view; calls `GET /api/v1/evidence` to see all captured trace-links.
4. **User analyzes coverage** — submits trace-link pairs to `POST /api/v1/coverage-matrix` to see a classification matrix (covered / partial / missing / conflict).
5. **User runs impact analysis** — selects changed artifacts and calls `POST /api/v1/impact` to see blast radius and affected nodes.
6. **User inspects forward/reverse traces** — queries trace neighbors via `GET /api/v1/trace/forward/:artifact_id` and `GET /api/v1/trace/reverse/:artifact_id`.
7. **User computes confidence** — compares requirement text against artifact text via `POST /api/v1/confidence`.
8. **User exports or reports** — uses the governance spec-check (`POST /api/v1/governance/spec-check`) to validate trace coverage against specifications.

### Success Criteria

- Dashboard displays server health, sprints, and teams
- Evidence list returns all ingested trace-links
- Coverage matrix classifies links correctly (covered/partial/missing/conflict)
- Impact analysis returns affected artifact IDs with depth, score, and path
- Spec-check governance returns pass/fail with detailed violations

### Failure Modes

| Failure                   | Impact                   | Mitigation                                              |
| ------------------------- | ------------------------ | ------------------------------------------------------- |
| Dashboard can't reach API | Shows error banner       | Check `VITE_API_BASE` env var; verify server is running |
| Coverage matrix is empty  | No trace-links exist yet | Ingest evidence first; check data pipeline              |
| Impact analysis times out | Large graph traversal    | Reduce max-depth; paginate results                      |
| Auth token expired        | 401 on API calls         | Renew JWT; check `GRAPHEON_JWT_SECRET` configuration    |

---

## Journey 3: MCP Integration — Agent Context Protocol

An MCP client (e.g., Claude Desktop, Codex, Forge) connects to the Grapheon MCP server for tool-based traceability operations.

| Attribute            | Detail                                                                                                             |
| -------------------- | ------------------------------------------------------------------------------------------------------------------ |
| **Goal**             | Provide MCP tools for agents to query trace-links, check health, and manage traceability from within their runtime |
| **Primary Actor**    | MCP Client (Claude Desktop, Codex CLI, Forge agent)                                                                |
| **Secondary Actors** | MCP Server (`grapheon-mcp`), Grapheon backend                                                                      |
| **Preconditions**    | `grapheon-mcp` binary is running in stdio/SSE mode; client is configured to connect                                |

### Steps

1. **MCP Client initializes** — sends `initialize` JSON-RPC request; server responds with protocol version and capabilities (`tools: {}`).
2. **Client discovers tools** — sends `tools/list`; server responds with available tools (currently: `get_health`).
3. **Client calls a tool** — sends `tools/call` with `name: "get_health"`.
4. **Server executes** — returns `{"status":"ok"}` as a text content item.
5. **Client processes result** — uses the health information to decide whether to proceed with traceability operations.

### Success Criteria

- MCP initialize completes with protocol version `2024-11-05`
- Tool list includes at least `get_health`
- Tool call returns the expected response shape
- Client can continue using MCP protocol after tool execution

### Failure Modes

| Failure                      | Impact                            | Mitigation                                              |
| ---------------------------- | --------------------------------- | ------------------------------------------------------- |
| MCP server not running       | Client cannot connect             | Ensure `grapheon-mcp` is started; check stdio transport |
| Invalid JSON-RPC payload     | Server ignores malformed messages | Validate request format before sending                  |
| Unknown tool called          | `isError: true` response          | Update client tool list after `tools/list`              |
| Content-Length framing error | Desync on stdio                   | Use compliant MCP SDK on client side                    |

---

## Journey 4: CLI Usage — Offline Traceability Management

An operator or developer uses the CLI to manage items, links, and projects without a running server.

| Attribute            | Detail                                                                              |
| -------------------- | ----------------------------------------------------------------------------------- |
| **Goal**             | Create, read, update, and delete traceability items and links from the command line |
| **Primary Actor**    | Developer / DevOps Engineer                                                         |
| **Secondary Actors** | Local SQLite database (state storage)                                               |
| **Preconditions**    | Python SDK installed; `tracertm` CLI available; SQLite database initialized         |

### Steps

1. **User initializes configuration** — runs `tracertm config init --database-url sqlite:///tracertm.db` to set up local state.
2. **User creates items** — creates items across views (FEATURE, CODE, TEST, etc.) using `tracertm item create`.
3. **User creates trace-links** — links items together with `tracertm link create --source <id> --target <id> --type <relationship>`.
4. **User lists and queries** — lists items (`tracertm item list`), views links (`tracertm link list`), searches (`tracertm search`).
5. **User checks consistency** — validates link graph with `tracertm link check-consistency` and `tracertm link validate`.
6. **User exports/imports** — exports traceability data via `tracertm link export` / `tracertm link import`.
7. **User syncs with server** — (optional) pushes local changes to running Grapheon server via HTTP sync endpoints.

### Success Criteria

- Local SQLite database is initialized and writeable
- Items are created with correct view, type, and status
- Links are created and visible in listings
- Consistency check passes (no dangling references)
- Export produces valid JSON/YAML output
- Import restores previously exported data

### Failure Modes

| Failure                          | Impact                          | Mitigation                            |
| -------------------------------- | ------------------------------- | ------------------------------------- |
| Database path incorrect          | Cannot initialize               | Verify path and permissions           |
| Missing required fields          | CLI validation error            | Use `--help` to check required flags  |
| Link references nonexistent item | Consistency check reports error | Re-check item IDs; create items first |
| Export file not writeable        | Export fails                    | Check filesystem permissions          |

---

## Journey 5: Dashboard — Operational Overview

A team lead or operator monitors system health, sprint progress, team metrics, and evidence coverage through the web dashboard.

| Attribute            | Detail                                                                              |
| -------------------- | ----------------------------------------------------------------------------------- |
| **Goal**             | Get a real-time overview of system health, traceability coverage, and team activity |
| **Primary Actor**    | Team Lead / Engineering Manager / SRE                                               |
| **Secondary Actors** | Dashboard Web App (React SPA), Grapheon Server (API backend)                        |
| **Preconditions**    | Grapheon server running; frontend built and deployed; data ingested                 |

### Steps

1. **User opens the Dashboard** — navigates to the Grapheon web app URL (or opens the desktop app from the system tray).
2. **Dashboard auto-loads data** — the React app fetches:
   - `GET /health` — backend health status
   - `GET /sdlc-pm/sprints` — active sprint list
   - `GET /org-intel/teams` — registered teams
3. **User views system status** — sees health indicator (green/red), team counts, sprint counts in status cards.
4. **User inspects teams** — browses team cards with member counts and descriptions.
5. **User inspects sprints** — views sprint timeline (start/end dates), status, and goal.
6. **Dashboard auto-refreshes** — polls every 30 seconds for updated data.

### Success Criteria

- Health card shows green "Healthy" status when server responds with `{"status":"ok"}`
- Team cards display correct team names, descriptions, and member counts
- Sprint cards show name, status badge, goal text, and date range
- UI gracefully handles empty states (no teams, no sprints)
- Auto-refresh updates data without page reload
- Error banner appears when API is unreachable

### Failure Modes

| Failure               | Impact                                     | Mitigation                                                 |
| --------------------- | ------------------------------------------ | ---------------------------------------------------------- |
| API server down       | Error banner shown; data stale             | Restart server; check `GRAPHEON_BIND_ADDR`                 |
| CORS misconfiguration | Browser blocks API requests                | Ensure server serves CORS headers for the dashboard origin |
| Empty database        | "No teams/sprints configured" empty states | Seeding needed; ingest data first                          |
| Slow API response     | Loading spinner persists                   | Check database performance; reduce data volume             |

---

## Journey 6: Ingestion — GitHub/Jira Issue Import

Bulk-import issues from GitHub or Jira as traceability artifacts with automatic trace-link creation from requirement references.

| Attribute            | Detail                                                                                                                          |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| **Goal**             | Import external issue tracking data and automatically create trace-links from `REQ-NNN` / `SPEC-NNN` references in issue bodies |
| **Primary Actor**    | CI/CD Pipeline / Developer                                                                                                      |
| **Secondary Actors** | GitHub API / Jira API (live fetch), Grapheon Server (persistence)                                                               |
| **Preconditions**    | Server running; external API credentials configured (or payload supplied)                                                       |

### Steps

1. **User triggers ingestion** — sends `POST /api/v1/ingest/github` or `POST /api/v1/ingest/jira` with credentials or issue payload.
2. **Server validates request** — checks auth, parses body.
3. **Server fetches or receives issues** — live fetch takes precedence when a complete configuration set is present: for GitHub, `GITHUB_TOKEN` plus `GITHUB_REPO`; for Jira, `JIRA_URL`, `JIRA_EMAIL`, `JIRA_API_TOKEN` and `JIRA_PROJECT_KEY` (`FR-INGEST-003`). If the set is incomplete, or no set is configured, the server uses the `issues` payload instead. A complete set whose API is unreachable fails loud rather than silently falling back.
4. **Server filters issues** — skips issues with missing/empty title.
5. **Server creates stories** — persists valid issues as `Story` records in the store.
6. **Server extracts trace-links** — scans issue body for `REQ-NNN` and `SPEC-NNN` patterns; creates `TraceLink` records for each match.
7. **Server returns result** — `BulkIngestionResult` with counts of processed, created, and errors.

### Success Criteria

- Issues with valid titles create Story records
- Issue bodies containing `REQ-NNN` patterns create corresponding trace-links
- Issues with missing/empty titles are silently skipped
- Total counts match expected input/output
- Errors array is empty for successful ingest
- Response includes total_processed, requirements_created, trace_links_created

### Failure Modes

| Failure                 | Impact                                 | Mitigation                                |
| ----------------------- | -------------------------------------- | ----------------------------------------- |
| No source configured    | 422 Unprocessable Entity               | Set env vars or supply `issues[]` in body |
| GitHub API unreachable  | 502 Bad Gateway                        | Check network; verify GITHUB_TOKEN        |
| Malformed issue data    | Issue skipped with logged error        | Validate data format before sending       |
| Database insert failure | Partial import with errors in response | Check database connectivity; retry        |
