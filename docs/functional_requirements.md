# Grapheon Functional Requirements Catalog

**Last updated**: 2026-07-07  
**Source of truth**: Codebase inventory + [`endpoint_traceability_map.md`](governance/policy/endpoint_traceability_map.md) + [`FEATURE_INVENTORY.md`](FEATURE_INVENTORY.md)

---

## Legend

| Field                   | Description                                                          |
| ----------------------- | -------------------------------------------------------------------- |
| **FR-ID**               | Unique functional requirement identifier                             |
| **Title**               | Short description                                                    |
| **Description**         | What the requirement entails                                         |
| **Priority**            | P0 (critical) / P1 (high) / P2 (medium) / P3 (low)                   |
| **Status**              | ✅ Implemented / 🟡 Partial / ❌ Missing / 🟢 Mounted / 🔴 Unmounted |
| **Acceptance Criteria** | Conditions that must be met                                          |
| **Test Coverage**       | Link to test file, test name, or "Not covered"                       |
| **Route**               | HTTP method + path (if applicable)                                   |

---

## 1. API / Health Probes

| FR-ID             | Title                            | Description                                                                                        | Priority | Status | Route          | Acceptance Criteria                                                  | Test Coverage                                     |
| ----------------- | -------------------------------- | -------------------------------------------------------------------------------------------------- | -------- | ------ | -------------- | -------------------------------------------------------------------- | ------------------------------------------------- |
| FR-API-HEALTH-001 | Liveness probe                   | Return HTTP 200 with `{"status":"ok"}` indicating the server is alive                              | P0       | ✅     | `GET /health`  | 200 response with JSON body `{"status":"ok"}`                        | `crates/grapheon-server/src/main.rs:421` (inline) |
| FR-API-HEALTH-002 | Readiness probe                  | Return HTTP 200 with `{"status":"ready","version":"..."}` indicating the server can accept traffic | P0       | ✅     | `GET /ready`   | 200 response with JSON body containing `status` and `version` fields | `crates/grapheon-server/src/main.rs:429` (inline) |
| FR-API-HEALTH-003 | Kubernetes liveness (alternate)  | Return HTTP 200 on `/healthz` for K8s liveness checks                                              | P0       | ✅     | `GET /healthz` | 200 response with `{"status":"ok"}`                                  | `crates/grapheon-server/src/main.rs:421` (inline) |
| FR-API-HEALTH-004 | Kubernetes readiness (alternate) | Return HTTP 200 on `/readyz` with version for K8s readiness checks                                 | P0       | ✅     | `GET /readyz`  | 200 response with `{"status":"ready","version":"..."}`               | `crates/grapheon-server/src/main.rs:429` (inline) |

## 2. Evidence Management

| FR-ID     | Title           | Description                                                       | Priority | Status | Route                  | Acceptance Criteria                                                                        | Test Coverage                                                                     |
| --------- | --------------- | ----------------------------------------------------------------- | -------- | ------ | ---------------------- | ------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| FR-EV-001 | List evidence   | Return all evidence items with their metadata                     | P0       | ✅     | `GET /evidence`        | Returns `EvidenceList` with `items` array and `count`; empty array when no evidence exists | `crates/grapheon-server/src/main.rs:636-647` + `sqlite_evidence_create_then_list` |
| FR-EV-002 | Create evidence | Persist a new evidence item with artifact_id, kind, url, metadata | P0       | ✅     | `POST /evidence`       | Returns `201 Created` with the created `EvidenceItem`; stores to DB via Store trait        | `crates/grapheon-server/src/main.rs:649-667` + `sqlite_evidence_create_then_list` |
| FR-EV-003 | Evidence health | Dedicated health endpoint for evidence subsystem                  | P1       | ✅     | `GET /evidence/health` | Returns `{"status":"ok"}`                                                                  | `crates/grapheon-server/src/main.rs:390` (reuses `health` handler)                |

## 3. Authentication & Authorization

| FR-ID       | Title                   | Description                                    | Priority | Status | Route                 | Acceptance Criteria                                                               | Test Coverage                                                                                 |
| ----------- | ----------------------- | ---------------------------------------------- | -------- | ------ | --------------------- | --------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| FR-AUTH-001 | Current user info       | Return authenticated user information          | P1       | 🟡     | `GET /api/v1/auth/me` | Returns user profile when authenticated; 401 when not                             | Not covered                                                                                   |
| FR-AUTH-002 | JWT middleware          | Validate JWT on protected API routes           | P1       | 🟡     | (middleware)          | Rejects requests without valid Bearer token with 401; allows valid tokens through | `src/tracertm/api/middleware/authz.py` (Python middleware; Rust does not have JWT middleware) |
| FR-AUTH-003 | Authz header validation | Validate authorization header shape and claims | P1       | 🟡     | (middleware)          | Returns structured error JSON on malformed Authorization headers                  | `src/tracertm/api/deps.py` (Python FastAPI)                                                   |

## 4. Traceability / Coverage / Impact

| FR-ID        | Title                   | Description                                                                                                               | Priority | Status       | Route                                      | Acceptance Criteria                                                                                                                                                               | Test Coverage                                    |
| ------------ | ----------------------- | ------------------------------------------------------------------------------------------------------------------------- | -------- | ------------ | ------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| FR-TRACE-001 | Code trace by component | Return traceability data for a given component ID                                                                         | P1       | 🔴 Unmounted | `GET /api/v1/code-trace/{component_id}`    | Returns component trace data when component exists; 404 when not found                                                                                                            | Not covered                                      |
| FR-TRACE-002 | Trace forward           | Return forward trace neighbors for an artifact                                                                            | P1       | ✅           | `POST /api/v1/trace/forward/:artifact_id`  | Returns list of target IDs that the given artifact links to                                                                                                                       | `neighbors_forward` test                         |
| FR-TRACE-003 | Trace reverse           | Return reverse trace neighbors for an artifact                                                                            | P1       | ✅           | `POST /api/v1/trace/reverse/:artifact_id`  | Returns list of source IDs that link to the given artifact                                                                                                                        | `neighbors_reverse` test                         |
| FR-TRACE-004 | Coverage matrix         | Build coverage matrix from trace-link pairs, classifying cells as covered/partial/missing/conflict, detecting stale links | P0       | ✅           | `POST /api/v1/coverage-matrix`             | Returns matrix with cells, stale count, total links; classification: `verifies >=0.9` → covered, `verifies/satisfies <0.9` → partial, `conflicts_with` → conflict, else → missing | `coverage_matrix_stale_link`, `coverage_*` tests |
| FR-TRACE-005 | Impact analysis         | Compute impact of changed artifacts through trace-link graph up to a configurable depth                                   | P0       | ✅           | `POST /api/v1/impact`                      | Returns affected nodes with depth, score, via paths; supports depth limit and truncation flag                                                                                     | `impact_*` tests                                 |
| FR-TRACE-006 | Blast radius            | Compute blast radius from changed artifacts                                                                               | P1       | ✅           | `POST /api/v1/blast-radius`                | Returns all reachable nodes with distance from seeds                                                                                                                              | `bfs_*` tests                                    |
| FR-TRACE-007 | Confidence scoring      | Compute Jaccard similarity confidence between requirement and artifact text                                               | P1       | ✅           | `POST /api/v1/confidence`                  | Returns confidence score (0.0-1.0) and rationale string                                                                                                                           | `jaccard_*` tests                                |
| FR-TRACE-008 | Forward impact          | Legacy forward impact query                                                                                               | P2       | 🔴 Unmounted | `GET /api/v1/impact/forward/{artifact_id}` | Returns forward impact data                                                                                                                                                       | Not covered                                      |
| FR-TRACE-009 | Reverse impact          | Legacy reverse impact query                                                                                               | P2       | 🔴 Unmounted | `GET /api/v1/impact/reverse/{artifact_id}` | Returns reverse impact data                                                                                                                                                       | Not covered                                      |
| FR-TRACE-010 | Impact bulk create      | Create impact records (legacy)                                                                                            | P2       | ✅           | `POST /api/v1/impact`                      | Accepts impact request and returns computed impact response                                                                                                                       | `tests/unit/test_governance_and_models.py`       |
| FR-TRACE-011 | Blast radius (legacy)   | Legacy blast-radius route (unmounted)                                                                                     | P2       | 🔴 Unmounted | `POST /api/v1/impact/blast-radius`         | Returns blast radius scoring                                                                                                                                                      | Not covered                                      |

## 5. Governance

| FR-ID      | Title                       | Description                                                                                                                                                                             | Priority | Status | Route                                | Acceptance Criteria                                                                                                                                                                                           | Test Coverage                              |
| ---------- | --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------- | ------ | ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| FR-GOV-001 | Spec-first governance check | Validate specifications against trace-links: checks for approval status, acceptance criteria, evidence links, implementation traces, test traces, duplicate spec IDs, and orphan traces | P0       | ✅     | `POST /api/v1/governance/spec-check` | Returns governance report with pass/fail status, violation list (codes: `duplicate_spec`, `not_approved`, `missing_acceptance`, `missing_evidence`, `missing_implementation`, `missing_test`, `orphan_trace`) | `tests/unit/test_governance_and_models.py` |

## 6. SDLC / Project Management

| FR-ID     | Title          | Description                                                      | Priority | Status | Route                   | Acceptance Criteria                                                | Test Coverage                    |
| --------- | -------------- | ---------------------------------------------------------------- | -------- | ------ | ----------------------- | ------------------------------------------------------------------ | -------------------------------- |
| FR-PM-001 | SDLC-PM health | Dedicated health endpoint for SDLC project management subsystem  | P1       | ✅     | `GET /sdlc-pm/health`   | Returns `{"status":"ok"}`                                          | Not covered                      |
| FR-PM-002 | List sprints   | Return all sprints with name, goal, dates, status                | P1       | ✅     | `GET /sdlc-pm/sprints`  | Returns array of Sprint objects; empty array when no sprints exist | `sqlite_sprint_create_then_list` |
| FR-PM-003 | List stories   | Return all stories with title, description, status, story points | P1       | ✅     | `GET /sdlc-pm/stories`  | Returns array of Story objects; empty array when no stories exist  | `story_optional_fields`          |
| FR-PM-004 | Create sprint  | Create a new sprint with name, goal, date range                  | P1       | ✅     | `POST /sdlc-pm/sprints` | Returns `201 Created` with Sprint object; stores to DB             | `sqlite_sprint_create_then_list` |

## 7. Org Intelligence

| FR-ID      | Title            | Description                                                               | Priority | Status | Route                    | Acceptance Criteria                                                     | Test Coverage         |
| ---------- | ---------------- | ------------------------------------------------------------------------- | -------- | ------ | ------------------------ | ----------------------------------------------------------------------- | --------------------- |
| FR-ORG-001 | Org-intel health | Dedicated health endpoint for org intelligence subsystem                  | P1       | ✅     | `GET /org-intel/health`  | Returns `{"status":"ok"}`                                               | Not covered           |
| FR-ORG-002 | Org metrics      | Return organizational metrics: total artifacts, coverage ratio, open gaps | P1       | ✅     | `GET /org-intel/metrics` | Returns MetricsResponse with total_artifacts, coverage_ratio, open_gaps | Not covered           |
| FR-ORG-003 | List teams       | Return all registered teams with name, description, members               | P1       | ✅     | `GET /org-intel/teams`   | Returns array of TeamResponse objects; empty when no teams exist        | `team_response_serde` |

## 8. Ingestion

| FR-ID         | Title                      | Description                                                                                                                                          | Priority | Status | Route                 | Acceptance Criteria                                                                                  | Test Coverage                                                                                                                               |
| ------------- | -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- | -------- | ------ | --------------------- | ---------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| FR-INGEST-001 | GitHub ingest              | Import issues from GitHub (live fetch via API or payload push). Auto-extract `REQ-NNN`/`SPEC-NNN` references from issue bodies to create trace-links | P0       | ✅     | `POST /ingest/github` | Creates Story + TraceLink records; returns BulkIngestionResult with counts; skips empty-title issues | `sqlite_ingest_github_payload_creates_stories`, `sqlite_ingest_creates_trace_links_from_req_refs`, `sqlite_ingest_skips_empty_title_issues` |
| FR-INGEST-002 | Jira ingest                | Import issues from Jira (live fetch via API or payload push). Auto-extract `REQ-NNN`/`SPEC-NNN` references from issue bodies                         | P0       | ✅     | `POST /ingest/jira`   | Creates Story + TraceLink records; returns BulkIngestionResult with counts                           | `sqlite_ingest_jira_payload_creates_stories`                                                                                                |
| FR-INGEST-003 | Ingest live fetch from env | When `GITHUB_TOKEN`+`GITHUB_REPO` or `JIRA_URL`+`JIRA_EMAIL`+`JIRA_API_TOKEN`+`JIRA_PROJECT_KEY` env vars are set, fetch issues live from the API    | P1       | ✅     | (in handler logic)    | Live fetch takes precedence over payload body; fails loud if env is set but API unreachable          | Not covered (requires live credentials)                                                                                                     |

## 9. Comments

| FR-ID      | Title          | Description                   | Priority | Status       | Route                                                  | Acceptance Criteria           | Test Coverage |
| ---------- | -------------- | ----------------------------- | -------- | ------------ | ------------------------------------------------------ | ----------------------------- | ------------- |
| FR-CMT-001 | List comments  | Return comments for an item   | P2       | 🔴 Unmounted | `GET /api/v1/items/{item_id}/comments`                 | Returns comment list for item | Not covered   |
| FR-CMT-002 | Create comment | Add a comment to an item      | P2       | 🔴 Unmounted | `POST /api/v1/items/{item_id}/comments`                | Creates comment; returns 201  | Not covered   |
| FR-CMT-003 | Delete comment | Remove a comment from an item | P2       | 🔴 Unmounted | `DELETE /api/v1/items/{item_id}/comments/{comment_id}` | Deletes comment; returns 204  | Not covered   |

## 10. CLI — Item Management

| FR-ID           | Title             | Description                                                         | Priority | Status | Command                     | Acceptance Criteria                            | Test Coverage |
| --------------- | ----------------- | ------------------------------------------------------------------- | -------- | ------ | --------------------------- | ---------------------------------------------- | ------------- |
| FR-CLI-ITEM-001 | Create item       | Create a new traceability item with view, type, status, description | P1       | ✅     | `tracertm item create`      | Item persisted locally; returns item ID        | Not covered   |
| FR-CLI-ITEM-002 | List items        | List items with optional view/status filters                        | P1       | ✅     | `tracertm item list`        | Returns items matching filters                 | Not covered   |
| FR-CLI-ITEM-003 | Show item         | Show detailed item information                                      | P1       | ✅     | `tracertm item show`        | Returns full item metadata                     | Not covered   |
| FR-CLI-ITEM-004 | Update item       | Update item fields (title, status, description)                     | P1       | ✅     | `tracertm item update`      | Fields updated; returns updated item           | Not covered   |
| FR-CLI-ITEM-005 | Delete item       | Delete an item with confirmation                                    | P1       | ✅     | `tracertm item delete`      | Item removed; confirmation required by default | Not covered   |
| FR-CLI-ITEM-006 | Bulk create items | Create multiple items at once                                       | P1       | ✅     | `tracertm item bulk_create` | All valid items created                        | Not covered   |
| FR-CLI-ITEM-007 | Bulk update items | Update multiple items matching criteria                             | P2       | ✅     | `tracertm item bulk_update` | Matching items updated                         | Not covered   |

## 11. CLI — Link Management

| FR-ID           | Title             | Description                                        | Priority | Status | Command                           | Acceptance Criteria                | Test Coverage |
| --------------- | ----------------- | -------------------------------------------------- | -------- | ------ | --------------------------------- | ---------------------------------- | ------------- |
| FR-CLI-LINK-001 | Create link       | Create a trace-link between two items              | P1       | ✅     | `tracertm link create`            | Link persisted; returns link ID    | Not covered   |
| FR-CLI-LINK-002 | List links        | List all links with optional source/target filters | P1       | ✅     | `tracertm link list`              | Returns links matching filters     | Not covered   |
| FR-CLI-LINK-003 | Show link         | Show detailed link information                     | P1       | ✅     | `tracertm link show`              | Returns full link metadata         | Not covered   |
| FR-CLI-LINK-004 | Delete link       | Delete a trace-link                                | P1       | ✅     | `tracertm link delete`            | Link removed                       | Not covered   |
| FR-CLI-LINK-005 | Bulk create links | Create multiple links at once                      | P1       | ✅     | `tracertm link bulk_create`       | All valid links created            | Not covered   |
| FR-CLI-LINK-006 | Bulk update links | Update multiple links                              | P2       | ✅     | `tracertm link bulk-update`       | Matching links updated             | Not covered   |
| FR-CLI-LINK-007 | Import links      | Import links from external format                  | P2       | ✅     | `tracertm link import`            | External data parsed and persisted | Not covered   |
| FR-CLI-LINK-008 | Export links      | Export links to external format                    | P2       | ✅     | `tracertm link export`            | Data written in expected format    | Not covered   |
| FR-CLI-LINK-009 | Check consistency | Validate link graph for dangling references        | P2       | ✅     | `tracertm link check-consistency` | Reports any inconsistencies found  | Not covered   |
| FR-CLI-LINK-010 | Validate links    | Validate link structure and rules                  | P2       | ✅     | `tracertm link validate`          | Reports validation results         | Not covered   |

## 12. CLI — Additional Commands

| FR-ID               | Title           | Description                         | Priority | Status | Command                   | Acceptance Criteria   | Test Coverage |
| ------------------- | --------------- | ----------------------------------- | -------- | ------ | ------------------------- | --------------------- | ------------- |
| FR-CLI-GRAPHEON-001 | Grapheon status | Show overall Grapheon system status | P2       | 🟡     | `grapheon status`         | Returns status output | Not covered   |
| FR-CLI-GRAPHEON-002 | List artifacts  | List available artifacts            | P2       | 🟡     | `grapheon list_artifacts` | Returns artifact list | Not covered   |

## 13. MCP Server

| FR-ID      | Title                  | Description                                                                         | Priority | Status | MCP Method                        | Acceptance Criteria                                                             | Test Coverage                                                                       |
| ---------- | ---------------------- | ----------------------------------------------------------------------------------- | -------- | ------ | --------------------------------- | ------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| FR-MCP-001 | MCP Initialize         | Respond to MCP initialize with protocol version and capabilities                    | P0       | ✅     | `initialize`                      | Returns `protocolVersion: "2024-11-05"`, `capabilities.tools: {}`, `serverInfo` | `crates/grapheon-mcp/src/main.rs:30-34`                                             |
| FR-MCP-002 | List tools             | List available MCP tools                                                            | P0       | ✅     | `tools/list`                      | Returns array of tool descriptors with name, description, inputSchema           | `crates/grapheon-mcp/src/main.rs:35-41`                                             |
| FR-MCP-003 | Get health tool        | Execute the `get_health` tool and return health status                              | P0       | ✅     | `tools/call` (name: `get_health`) | Returns text content with `{"status":"ok"}`                                     | `crates/grapheon-mcp/src/main.rs:42-48`                                             |
| FR-MCP-004 | Unknown tool handling  | Return error for unknown tool calls                                                 | P1       | ✅     | `tools/call` (unknown name)       | Returns `isError: true` with descriptive message                                | `crates/grapheon-mcp/src/main.rs:46-48`                                             |
| FR-MCP-005 | Content-Length framing | Properly frame JSON-RPC messages with Content-Length headers per MCP transport spec | P0       | ✅     | (transport)                       | Messages are framed and parsed correctly; malformed headers handled gracefully  | `read_message`/`write_message` functions at `crates/grapheon-mcp/src/main.rs:61-98` |

## 14. Core Rust Modules

| FR-ID       | Title                   | Description                                                                                                                           | Priority | Status | Module                                                          | Acceptance Criteria                                                              | Test Coverage                                                |
| ----------- | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | -------- | ------ | --------------------------------------------------------------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| FR-CORE-001 | Pluggable store trait   | Abstract `Store` trait supporting SQLite and Postgres backends with evidence, sprint, story, trace-link, team, and metrics operations | P0       | ✅     | `crates/grapheon-server/src/store.rs`                           | Both SqliteStore and PgStore implement all trait methods                         | `sqlite_*` tests cover SQLite backend                        |
| FR-CORE-002 | Store evidence          | Create and list evidence items via Store trait                                                                                        | P0       | ✅     | `Store::list_evidence`, `Store::create_evidence`                | Items persisted and retrievable                                                  | `sqlite_evidence_create_then_list`                           |
| FR-CORE-003 | Store sprints           | Create and list sprints via Store trait                                                                                               | P1       | ✅     | `Store::list_sprints`, `Store::create_sprint`                   | Sprints persisted with status=`planned` by default                               | `sqlite_sprint_create_then_list`                             |
| FR-CORE-004 | Store stories           | Create and list stories via Store trait                                                                                               | P1       | ✅     | `Store::list_stories`, `Store::create_story`                    | Stories persisted with optional sprint_id and story_points                       | `sqlite_create_story_and_trace_link_round_trip`              |
| FR-CORE-005 | Store trace-links       | Create persistent trace-link records                                                                                                  | P0       | ✅     | `Store::create_trace_link`                                      | Trace-links persisted with source, relationship, confidence                      | `sqlite_create_story_and_trace_link_round_trip`              |
| FR-CORE-006 | Store teams             | List teams via Store trait                                                                                                            | P1       | ✅     | `Store::list_teams`                                             | Teams returned from persistence                                                  | `team_response_serde`                                        |
| FR-CORE-007 | Store metrics           | Count evidence items for metrics                                                                                                      | P1       | ✅     | `Store::count_evidence`                                         | Returns accurate count                                                           | `sqlite_evidence_create_then_list` (includes count_evidence) |
| FR-CORE-008 | Ingest pipeline         | Issue parsing, filtering, and persistence from GitHub/Jira payloads; REQ-NNN/SPEC-NNN pattern extraction for auto trace-linking       | P0       | ✅     | `crates/grapheon-server/src/ingest.rs`                          | Filters empty titles; creates stories + trace-links; returns BulkIngestionResult | `sqlite_ingest_*` tests                                      |
| FR-CORE-009 | Graph algorithms        | BFS traversal, adjacency building, neighbor resolution for trace-link graphs                                                          | P0       | ✅     | `build_adjacency`, `bfs_distances`, `neighbors_of` in `main.rs` | Traverses directed graph correctly; handles cycles; supports depth limi          | `bfs_*`, `neighbors_*`, `impact_*` tests                     |
| FR-CORE-010 | Coverage classification | Classify trace-link coverage as covered/partial/missing/conflict based on relationship and confidence                                 | P0       | ✅     | `classify_coverage` in `main.rs`                                | Correct classification for all input combinations                                | `coverage_*` tests                                           |

## 15. Edge (Cloudflare Workers)

| FR-ID       | Title                  | Description                                                     | Priority | Status | Route                                          | Acceptance Criteria                                                                | Test Coverage                           |
| ----------- | ---------------------- | --------------------------------------------------------------- | -------- | ------ | ---------------------------------------------- | ---------------------------------------------------------------------------------- | --------------------------------------- |
| FR-EDGE-001 | Edge health            | Health probes on Cloudflare Workers edge                        | P1       | ✅     | `GET /health`, `/healthz`, `/ready`, `/readyz` | Returns 200 with status JSON                                                       | `crates/grapheon-edge/src/lib.rs:73-84` |
| FR-EDGE-002 | Edge coverage matrix   | Compute coverage matrix on edge (stateless, from payload)       | P1       | ✅     | `POST /api/v1/coverage-matrix`                 | Same as server coverage matrix computation                                         | `coverage_matrix_counts_stale_links`    |
| FR-EDGE-003 | Edge org-intel metrics | Org metrics with KV read-through caching (5-min TTL)            | P1       | ✅     | `GET /org-intel/metrics`                       | Returns metrics from KV cache or computes on miss; sets `x-cache: HIT/MISS` header | `cache_key_*` tests                     |
| FR-EDGE-004 | Edge stub endpoints    | Return 501 Not Implemented for endpoints not yet ported to edge | P1       | ✅     | Multiple `POST` routes                         | Returns 501 with `{"error":"not implemented"}`                                     | `not_implemented` handler               |

## 16. Desktop App (Electrobun)

| FR-ID          | Title                   | Description                                                                                    | Priority | Status | Area                     | Acceptance Criteria                                                   | Test Coverage                   |
| -------------- | ----------------------- | ---------------------------------------------------------------------------------------------- | -------- | ------ | ------------------------ | --------------------------------------------------------------------- | ------------------------------- |
| FR-DESKTOP-001 | System tray             | Desktop app stays alive in system tray when window is closed; tray menu shows Show/Reload/Quit | P1       | ✅     | `frontend/apps/desktop/` | Tray icon present; menu items functional                              | Not covered                     |
| FR-DESKTOP-002 | External URL loading    | Load Grapheon web UI from configurable external URL (default: GitHub Pages)                    | P1       | ✅     | `frontend/apps/desktop/` | WKWebView loads configured URL; `GRAPHEON_URL` env var override works | Not covered                     |
| FR-DESKTOP-003 | Minimal RPC             | Webview can call native functions: `getTargetUrl()`, `getVersion()`, `reload()`                | P2       | ✅     | `frontend/apps/desktop/` | RPC calls return expected values                                      | `tests/e2e_desktop.test.ts`     |
| FR-DESKTOP-004 | Desktop build & package | Cross-platform build and packaging via Electrobun                                              | P2       | ✅     | `frontend/apps/desktop/` | Build produces runnable app for target OS                             | CI gate (`release-desktop.yml`) |

## 17. Dashboard / Frontend

| FR-ID     | Title                    | Description                                               | Priority | Status | Component       | Acceptance Criteria                                                            | Test Coverage |
| --------- | ------------------------ | --------------------------------------------------------- | -------- | ------ | --------------- | ------------------------------------------------------------------------------ | ------------- |
| FR-UI-001 | Dashboard health card    | Display server health status with green/red indicator     | P1       | ✅     | `Dashboard.jsx` | Shows "Healthy" when health endpoint returns ok; shows "Checking..." otherwise | Not covered   |
| FR-UI-002 | Dashboard team listing   | Display teams with name, description, member count        | P1       | ✅     | `Dashboard.jsx` | Renders team cards; shows "No teams configured yet" empty state                | Not covered   |
| FR-UI-003 | Dashboard sprint listing | Display sprints with name, goal, status badge, date range | P1       | ✅     | `Dashboard.jsx` | Renders sprint cards with colored status badges; shows empty state             | Not covered   |
| FR-UI-004 | Auto-refresh             | Dashboard polls API every 30 seconds for fresh data       | P1       | ✅     | `Dashboard.jsx` | `setInterval(fetchData, 30000)` active; data updates without page reload       | Not covered   |
| FR-UI-005 | Error banner             | Show error banner when API is unreachable                 | P1       | ✅     | `Dashboard.jsx` | Error message displayed in styled banner when API calls fail                   | Not covered   |
| FR-UI-006 | Loading spinner          | Show loading state while data is being fetched            | P1       | ✅     | `Dashboard.jsx` | Spinner displayed during initial load; hidden when data arrives                | Not covered   |

## 18. Observability / Python SDK

| FR-ID      | Title                         | Description                                                       | Priority | Status | Location                                        | Acceptance Criteria                                   | Test Coverage |
| ---------- | ----------------------------- | ----------------------------------------------------------------- | -------- | ------ | ----------------------------------------------- | ----------------------------------------------------- | ------------- |
| FR-OBS-001 | Request ID middleware         | Attach `x-request-id` header to all API requests for traceability | P1       | ✅     | `src/tracertm/api/middleware/request_id.py`     | Every response includes `x-request-id` header         | Not covered   |
| FR-OBS-002 | CORS middleware               | Allow cross-origin requests from configured origins               | P1       | ✅     | `src/tracertm/api/middleware/cors.py`           | CORS headers present on preflight and actual requests | Not covered   |
| FR-OBS-003 | Self-tracing pytest plugin    | Pytest plugin that emits evidence during test execution           | P1       | ✅     | `src/tracertm/self_tracing/pytest_plugin.py`    | Tests produce traceability evidence autonomatically   | Not covered   |
| FR-OBS-004 | Self-tracing evidence emitter | Evidence emitter service for self-tracing                         | P1       | ✅     | `src/tracertm/self_tracing/evidence_emitter.py` | Evidence records generated from test runs             | Not covered   |
| FR-OBS-005 | MLflow compatibility          | MLflow compatibility layer for experiment tracking                | P2       | ✅     | `src/tracertm/mlflow_compat.py`                 | MLflow API calls map to Grapheon primitives           | Not covered   |

## 19. Index of Existing FRs (from `endpoint_traceability_map.md`)

The following FR-IDs are defined in the governance traceability map and are canonical references. The sections above expand on them with additional detail and coverage status.

| FR-ID             | Route                                                  | Mount Status                            | Test Linkage                               |
| ----------------- | ------------------------------------------------------ | --------------------------------------- | ------------------------------------------ |
| FR-API-HEALTH-001 | `GET /health`                                          | ✅ Mounted                              | Not covered                                |
| FR-API-HEALTH-002 | `GET /ready`                                           | ✅ Mounted                              | Not covered                                |
| FR-AUTH-001       | `GET /api/v1/auth/me`                                  | ✅ Mounted (Python FastAPI)             | Not covered                                |
| FR-TRACE-001      | `GET /api/v1/code-trace/{component_id}`                | ❌ Unmounted                            | Not covered                                |
| FR-EV-001         | `GET /api/v1/evidence`                                 | ✅ Mounted (Rust: `/evidence`)          | Not covered                                |
| FR-EV-002         | `POST /api/v1/evidence`                                | ✅ Mounted (Rust: `/evidence`)          | Not covered                                |
| FR-EV-003         | `GET /api/v1/evidence/health`                          | ✅ Mounted (Rust: `/evidence/health`)   | Not covered                                |
| FR-TRACE-008      | `GET /api/v1/impact/forward/{artifact_id}`             | ❌ Unmounted                            | Not covered                                |
| FR-TRACE-009      | `GET /api/v1/impact/reverse/{artifact_id}`             | ❌ Unmounted                            | Not covered                                |
| FR-TRACE-010      | `POST /api/v1/impact`                                  | ✅ Mounted                              | `tests/unit/test_governance_and_models.py` |
| FR-TRACE-011      | `POST /api/v1/impact/blast-radius`                     | ❌ Unmounted                            | Not covered                                |
| FR-TRACE-004      | `POST /api/v1/coverage-matrix`                         | ✅ Mounted                              | `tests/unit/test_governance_and_models.py` |
| FR-GOV-001        | `POST /api/v1/governance/spec-check`                   | ✅ Mounted                              | `tests/unit/test_governance_and_models.py` |
| FR-TRACE-007      | `POST /api/v1/confidence`                              | ✅ Mounted                              | Not covered                                |
| FR-ORG-001        | `GET /api/v1/org-intel/health`                         | ✅ Mounted (Rust: `/org-intel/health`)  | Not covered                                |
| FR-ORG-002        | `GET /api/v1/org-intel/metrics`                        | ✅ Mounted (Rust: `/org-intel/metrics`) | Not covered                                |
| FR-ORG-003        | `GET /api/v1/org-intel/teams`                          | ✅ Mounted (Rust: `/org-intel/teams`)   | Not covered                                |
| FR-PM-001         | `GET /api/v1/sdlc-pm/health`                           | ✅ Mounted (Rust: `/sdlc-pm/health`)    | Not covered                                |
| FR-PM-002         | `GET /api/v1/sdlc-pm/sprints`                          | ✅ Mounted (Rust: `/sdlc-pm/sprints`)   | Not covered                                |
| FR-PM-003         | `GET /api/v1/sdlc-pm/stories`                          | ✅ Mounted (Rust: `/sdlc-pm/stories`)   | Not covered                                |
| FR-PM-004         | `POST /api/v1/sdlc-pm/sprints`                         | ✅ Mounted (Rust: `/sdlc-pm/sprints`)   | Not covered                                |
| FR-INGEST-001     | `POST /api/v1/ingest/github`                           | ✅ Mounted (Rust: `/ingest/github`)     | Not covered                                |
| FR-INGEST-002     | `POST /api/v1/ingest/jira`                             | ✅ Mounted (Rust: `/ingest/jira`)       | Not covered                                |
| FR-CMT-001        | `GET /api/v1/items/{item_id}/comments`                 | ❌ Unmounted                            | Not covered                                |
| FR-CMT-002        | `POST /api/v1/items/{item_id}/comments`                | ❌ Unmounted                            | Not covered                                |
| FR-CMT-003        | `DELETE /api/v1/items/{item_id}/comments/{comment_id}` | ❌ Unmounted                            | Not covered                                |

> **Note on route path differences**: The Rust `grapheon-server` hosts endpoints under different paths than the legacy Python FastAPI server. The Rust server mounts evidence/sprints/stories/teams/sdlc/org-intel/ingest routes at the root level (e.g., `/evidence`, `/sdlc-pm/sprints`), while the Python server uses `/api/v1/evidence`, `/api/v1/sdlc-pm/sprints`. The governance map references the Python FastAPI convention.

---

## Summary

| Domain                | FR Count | Implemented | Partial | Missing | Unmounted |
| --------------------- | -------- | ----------- | ------- | ------- | --------- |
| API / Health          | 4        | 4           | 0       | 0       | 0         |
| Evidence              | 3        | 3           | 0       | 0       | 0         |
| Auth                  | 3        | 0           | 2       | 1       | 0         |
| Traceability / Impact | 11       | 6           | 0       | 0       | 5         |
| Governance            | 1        | 1           | 0       | 0       | 0         |
| SDLC-PM               | 4        | 4           | 0       | 0       | 0         |
| Org Intelligence      | 3        | 3           | 0       | 0       | 0         |
| Ingestion             | 3        | 3           | 0       | 0       | 0         |
| Comments              | 3        | 0           | 0       | 0       | 3         |
| CLI — Items           | 7        | 7           | 0       | 0       | 0         |
| CLI — Links           | 10       | 10          | 0       | 0       | 0         |
| CLI — Additional      | 2        | 0           | 2       | 0       | 0         |
| MCP Server            | 5        | 5           | 0       | 0       | 0         |
| Core Rust Modules     | 10       | 10          | 0       | 0       | 0         |
| Edge (Workers)        | 4        | 4           | 0       | 0       | 0         |
| Desktop App           | 4        | 4           | 0       | 0       | 0         |
| Dashboard / UI        | 6        | 6           | 0       | 0       | 0         |
| Observability / SDK   | 5        | 5           | 0       | 0       | 0         |
| **Total**             | **88**   | **75**      | **4**   | **1**   | **8**     |
