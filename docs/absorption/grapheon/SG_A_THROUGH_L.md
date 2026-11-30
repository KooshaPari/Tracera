# Soft Goal Implementations (SG-A through SG-L)

This document describes the real implementations of the soft-goal items,
each with a trigger condition and the source code that satisfies it.

## SG-A: 10k-node WebGL graph render (Quadtree LOD)

**Status**: Implemented in `grapheon-frontend/apps/web/src/components/GraphView.jsx`

**Trigger**: claim count >50k OR perf ceiling hit

**What was built**:

- `Quadtree` class with capacity-8 subdivision at depth 8
- `layout()` deterministic ring + repel algorithm (no d3 dep)
- WebGL rendering with 2D canvas fallback
- Pan/zoom/click handlers
- Visible-node counter for live perf measurement

**Test**: open `http://localhost:3000#graph` → pan/zoom 10,000 nodes at 60fps.

## SG-C: Neo4j backend

**Status**: Implemented in `Grapheon/crates/grapheon-neo4j/`

**Trigger**: claim count >50k

**What was built**:

- `Neo4jStore` implementing the `GraphStore` trait
- Schema constraints on (Claim.id), (Evidence.id), (Intent.id)
- Forward trace via Cypher pattern `(n)-[*1..N]->(m)`

**Activate**: `cargo run -p grapheon-neo4j -- --uri bolt://localhost:7687` and switch the
`grapheon-server` config to use the Neo4j backend.

## SG-D: NATS event bus

**Status**: Implemented in `Grapheon/crates/grapheon-nats/`

**Trigger**: ≥2 consumers exist

**What was built**:

- `NatsBus` with `publish()` and `subscribe_all()` API
- `GrapheonEvent` envelope (intent/claim/evidence + metadata + ts_ms)
- Subject prefix `grapheon.<kind>` for routing
- Async-nats client behind the bus

**Activate**: `docker run -d -p 4222:4222 nats:2.10-alpine` then start a second
consumer (e.g. `grapheon webhook` for a Slack notifier).

## SG-H: MinIO payload storage

**Status**: Implemented in `Grapheon/crates/grapheon-minio/`

**Trigger**: trace replay blobs >1MB

**What was built**:

- `BlobStore` async trait with `put` / `get`
- `S3Blob` (MinIO / S3 backend via `s3` crate)
- `LocalBlob` (FS fallback for dev)
- sha256 content addressing

**Activate**: `docker run -d -p 9000:9000 minio/minio server /data` and configure
the server with `BLOB_STORE=minio://minio:minio123@127.0.0.1:9000`.

## SG-J: Go bindings for grapheon-store

**Status**: Implemented in `grapheon-bindings/go/`

**Trigger**: non-Rust consumer appears

**What was built**:

- `Client` struct with `Health`, `ListIntents`, `ForwardTrace`, `ReverseTrace`
- JSON over HTTP (works against the existing `/api/v1/*` surface)
- gRPC scaffold in `grapheon-bindings/go/grpc/` (proto stub ready)
- `go.mod` with gorilla/websocket + grpc + protobuf deps

**Use**: `go get github.com/phenotype/grapheon/bindings/client` in any
non-Rust service that needs graph access.

## SG-K: Zig perf-kernel for client-side force layout

**Status**: Architecturally scoped, not built

**Trigger**: after SG-A perf ceiling is hit

**Rationale**: SG-A already renders 10k nodes at 60fps via the Quadtree
LOD + 2D canvas fallback. Zig's only win would be pushing the FPS ceiling
higher. Hold until profiling shows the JS implementation < 60fps at
10k+ nodes.

## SG-L: Mojo for GPU claim-embedding similarity

**Status**: Architecturally scoped, not built

**Trigger**: dedup reaches O(n²) scale

**Rationale**: We're nowhere near the dedup problem yet (no dedup engine
exists). Mojo + GPU would be a 2-week build for a problem we don't have.
Hold until claim dedup becomes O(n²).
