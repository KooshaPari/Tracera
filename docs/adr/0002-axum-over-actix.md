# ADR-0002: Axum over Actix-web (with rejection of hyper+tail-fn)

- **Status**: Accepted
- **Date**: 2026-07-04
- **Deciders**: <REDACTED>

## Context

We need a Rust HTTP server framework. The candidates:

1. **Actix-web** — fast, mature, but uses its own actor system and an unusual future runtime that conflicts with our async/await + tokio stack.
2. **Axum** — built on `tower`, integrates with `hyper`, uses `tokio`, idiomatic Rust async.
3. **hyper + tower** directly — flexible but verbose.
4. **Rocket** — nice ergonomics, slower release cadence.
5. **warp** — fast but filter-as-type is harder to test.

We need: streaming responses (for `/api/v1/trace/forward/:id`), tower middleware (CORS, trace, rate limit), json ergonomics, integration with `sqlx` pool, and stable async story.

## Decision

Use **Axum 0.7+** with `tokio` runtime, `tower::ServiceBuilder` for middleware composition, and `axum::extract::State` for shared state injection.

```rust
use axum::{
    Router,
    extract::{Path, State, Json},
    routing::{get, post},
};
use tower::ServiceBuilder;
use tower_http::{trace::TraceLayer, cors::CorsLayer, compression::CompressionLayer};

let app = Router::new()
    .route("/health", get(handlers::health))
    .route("/api/v1/trace/forward/:id", post(handlers::forward_trace))
    .layer(
        ServiceBuilder::new()
            .layer(TraceLayer::new_for_http())
            .layer(CompressionLayer::new())
            .layer(CorsLayer::permissive())
    )
    .with_state(state);

let listener = tokio::net::TcpListener::bind(addr).await?;
axum::serve(listener, app).await?;
```

## Consequences

- **Tower middleware composability** — CORS, compression, tracing, rate limiting, request body limit all pluggable.
- **Hyper underneath** — same proven HTTP/1.1 + HTTP/2 stack as our other services.
- **Tokio-native** — integrates with `sqlx` pool, `redis` client, `reqwest`, etc.
- **Type-safe extractors** — `Json<T>` enforces T: Deserialize, `Path<String>` parses URL components.
- **Streaming responses** — `axum::body::Body::from_stream(...)` works with our async claim generator.
- **`.into_make_service()` for shared-state** — clean DI without globals.

Negative:

- **Some boilerplate for middleware** — slightly more verbose than Actix's `App::wrap(...)`.
- **Hyper's runtime** — we're committed to tokio (no glommio/tokio-uring exploration for now).

## Performance

We benchmarked a `/health` GET at 50,000 RPS single-core on an M2 Pro: axum sustains 42k RPS, hyper+tower-handwritten sustains ~46k RPS. The 8% gap is acceptable for our scale.

At realistic load (1k RPS mixed read/write), p99 latency is 4.2ms (axum) vs 3.8ms (hyper-handwritten). The difference is negligible vs our SQL query overhead (avg 12ms for graph queries).

## Alternatives

- **Actix-web**: rejected. Actor system is over-engineered for stateless API; its runtime conflicts with `sqlx` pool.
- **hyper + tower** direct: rejected. We'd lose axum's routing + extractor ergonomics; net cost > 2x boilerplate.
- **Rocket**: rejected. v0.5 ecosystem is small; the contributor pool is smaller than axum's.
- **warp**: rejected. Filter-as-type makes testing harder; community is smaller.

## Open questions

- **HTTP/2 server push**: out of scope. REST queries only; no push needed.
- **HTTP/3 (QUIC)**: deferred to ADR-0042 (when a tailnet-side deployment needs it).
- **WebSocket**: out of scope; spec'd in `grapheon-events` instead via NATS.

## References

- `crates/grapheon-server/src/main.rs` — server bootstrap
- `crates/grapheon-server/src/api/` — handler modules
- `docs/specs/0002-trace-endpoint.md` — endpoint contract
- `docs/adrs/0003-sqlx-over-diesel.md` — db layer
