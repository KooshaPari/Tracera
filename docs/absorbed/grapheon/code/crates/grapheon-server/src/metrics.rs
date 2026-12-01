// ---------------------------------------------------------------------------
// Prometheus metrics module (C05 L43 remediation)
//
// Exposes a `/metrics` endpoint in Prometheus text format with:
//   - http_requests_total (counter, by method + route + status)
//   - http_request_duration_seconds (histogram, by method + route)
//   - grapheon_build_info (gauge, compile-time constant)
//
// A tower (axum) middleware automatically captures per-request metrics.
// ---------------------------------------------------------------------------

use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use prometheus::{
    histogram_opts, opts, register_counter_vec, register_gauge, register_histogram_vec,
    CounterVec, Encoder, Gauge, HistogramVec, TextEncoder,
};
use std::sync::OnceLock;
use tracing::warn;

// ---------------------------------------------------------------------------
// Singleton registry + metric handles
// ---------------------------------------------------------------------------

static METRICS: OnceLock<Metrics> = OnceLock::new();

struct Metrics {
    http_requests_total: CounterVec,
    http_request_duration_seconds: HistogramVec,
    build_info: Gauge,
    registry: prometheus::Registry,
}

fn metrics() -> &'static Metrics {
    METRICS.get_or_init(|| {
        let registry = prometheus::Registry::new();

        let http_requests_total = register_counter_vec!(
            opts!("http_requests_total", "Total HTTP requests by method, route, and status"),
            &["method", "route", "status"]
        )
        .unwrap();
        registry
            .register(Box::new(http_requests_total.clone()))
            .unwrap();

        let http_request_duration_seconds = register_histogram_vec!(
            histogram_opts!(
                "http_request_duration_seconds",
                "HTTP request duration in seconds by method and route"
            ),
            &["method", "route"]
        )
        .unwrap();
        registry
            .register(Box::new(http_request_duration_seconds.clone()))
            .unwrap();

        let build_info = register_gauge!(
            opts!("grapheon_build_info", "Build information (version, timestamp)")
                .const_label("version", env!("CARGO_PKG_VERSION"))
        )
        .unwrap();
        build_info.set(1.0);
        registry.register(Box::new(build_info.clone())).unwrap();

        Metrics {
            http_requests_total,
            http_request_duration_seconds,
            build_info,
            registry,
        }
    })
}

// ---------------------------------------------------------------------------
// Axum middleware — record metrics for every request
// ---------------------------------------------------------------------------

pub async fn metrics_middleware(req: Request, next: Next) -> Response {
    let start = std::time::Instant::now();
    let method = req.method().to_string();
    // Use URI path as a reasonable route label.
    let route = req.uri().path().to_string();

    let response = next.run(req).await;

    let duration = start.elapsed().as_secs_f64();
    let status = response.status().as_u16().to_string();

    let m = metrics();
    m.http_requests_total
        .with_label_values(&[&method, &route, &status])
        .inc();
    m.http_request_duration_seconds
        .with_label_values(&[&method, &route])
        .observe(duration);

    response
}

// ---------------------------------------------------------------------------
// /metrics handler — render Prometheus text format
// ---------------------------------------------------------------------------

pub async fn metrics_handler() -> impl IntoResponse {
    let m = metrics();
    let encoder = TextEncoder::new();
    let metric_families = m.registry.gather();
    let mut buf = Vec::new();
    match encoder.encode(&metric_families, &mut buf) {
        Ok(()) => (
            StatusCode::OK,
            [("Content-Type", "text/plain; charset=utf-8")],
            buf,
        ),
        Err(e) => {
            warn!("metrics: encoding error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                [("Content-Type", "text/plain; charset=utf-8")],
                Vec::from(b"metrics encoding error\n" as &[u8]),
            )
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request, middleware, routing::get, Router};
    use tower::ServiceExt;

    #[tokio::test]
    async fn metrics_endpoint_returns_prometheus_format() {
        let app = Router::new()
            .route("/metrics", get(metrics_handler))
            .route("/ok", get(|| async { "ok" }))
            .layer(middleware::from_fn(metrics_middleware));

        // Hit the middleware once so counters increment.
        let _ = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/ok")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        // Read /metrics — check status and content-type header.
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/metrics")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers().get("content-type").unwrap().to_str().unwrap(),
            "text/plain; charset=utf-8"
        );
    }
}
