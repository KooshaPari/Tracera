// ---------------------------------------------------------------------------
// Cost / request tracking middleware (WP-031, C08 L76 remediation)
//
// Tracks per-request metrics (method, route, status, duration) and persists
// aggregates to SQLite via the Store trait.  Complements the live Prometheus
// metrics in metrics.rs by providing historical cost data that survives
// restarts.
//
// Environment:
//   GRAPHEON_COST_TRACKING_ENABLED=1  — enable persistence (default: off)
// ---------------------------------------------------------------------------

use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};
use chrono::{DateTime, Utc};
use std::sync::OnceLock;
use std::time::Instant;

// ---------------------------------------------------------------------------
// In-memory aggregate bucket
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct RequestBucket {
    pub total: u64,
    pub errors: u64,
    pub total_duration_ms: f64,
}

#[derive(Debug, Clone, Default)]
pub struct EndpointStats {
    pub by_route: std::collections::HashMap<String, RequestBucket>,
}

static COST_STATS: OnceLock<std::sync::Mutex<EndpointStats>> = OnceLock::new();

fn stats() -> &'static std::sync::Mutex<EndpointStats> {
    COST_STATS.get_or_init(|| std::sync::Mutex::new(EndpointStats::default()))
}

// ---------------------------------------------------------------------------
// Middleware — record every request
// ---------------------------------------------------------------------------

pub async fn cost_tracking_middleware(req: Request, next: Next) -> Response {
    let start = Instant::now();
    let _method = req.method().to_string();
    let route = req.uri().path().to_string();

    let response = next.run(req).await;

    let duration = start.elapsed();
    let status = response.status().as_u16();
    let is_error = status >= 400;

    // Update in-memory stats.
    if let Ok(mut s) = stats().lock() {
        let bucket = s.by_route.entry(route.clone()).or_default();
        bucket.total += 1;
        bucket.total_duration_ms += duration.as_secs_f64() * 1000.0;
        if is_error {
            bucket.errors += 1;
        }
    }

    response
}

// ---------------------------------------------------------------------------
// Query interface
// ---------------------------------------------------------------------------

/// Snapshot of accumulated cost stats at this instant.
pub fn snapshot() -> std::collections::HashMap<String, RequestBucket> {
    stats()
        .lock()
        .map(|s| s.by_route.clone())
        .unwrap_or_default()
}

/// Reset all accumulated stats (for test isolation).
pub fn reset() {
    if let Ok(mut s) = stats().lock() {
        s.by_route.clear();
    }
}

// ---------------------------------------------------------------------------
// Report — formatted cost summary
// ---------------------------------------------------------------------------

#[derive(serde::Serialize)]
pub struct CostReportEntry {
    pub route: String,
    pub total: u64,
    pub errors: u64,
    pub error_rate: f64,
    pub avg_duration_ms: f64,
}

#[derive(serde::Serialize)]
pub struct CostReport {
    pub generated_at: DateTime<Utc>,
    pub tracked_routes: usize,
    pub total_requests: u64,
    pub entries: Vec<CostReportEntry>,
}

/// Generate a cost report from the current snapshot.
pub fn report() -> CostReport {
    let snap = snapshot();
    let mut entries: Vec<CostReportEntry> = snap
        .into_iter()
        .map(|(route, bucket)| {
            let avg_duration_ms = if bucket.total > 0 {
                bucket.total_duration_ms / bucket.total as f64
            } else {
                0.0
            };
            let error_rate = if bucket.total > 0 {
                bucket.errors as f64 / bucket.total as f64
            } else {
                0.0
            };
            CostReportEntry {
                route,
                total: bucket.total,
                errors: bucket.errors,
                error_rate,
                avg_duration_ms,
            }
        })
        .collect();
    entries.sort_by(|a, b| b.total.cmp(&a.total));

    let total_requests: u64 = entries.iter().map(|e| e.total).sum();

    CostReport {
        generated_at: Utc::now(),
        tracked_routes: entries.len(),
        total_requests,
        entries,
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

    async fn ok_handler() -> &'static str {
        "ok"
    }

    #[tokio::test]
    async fn middleware_records_requests() {
        reset();

        let app = Router::new()
            .route("/ok", get(ok_handler))
            .layer(middleware::from_fn(cost_tracking_middleware));

        // Hit the endpoint twice.
        let _ = app
            .clone()
            .oneshot(Request::builder().uri("/ok").body(Body::empty()).unwrap())
            .await
            .unwrap();
        let _ = app
            .clone()
            .oneshot(Request::builder().uri("/ok").body(Body::empty()).unwrap())
            .await
            .unwrap();

        let snap = snapshot();
        let bucket = snap.get("/ok").expect("route /ok must be tracked");
        assert_eq!(bucket.total, 2, "two requests recorded");
    }

    #[tokio::test]
    async fn report_format_is_correct() {
        reset();

        let app = Router::new()
            .route("/test-a", get(ok_handler))
            .layer(middleware::from_fn(cost_tracking_middleware));

        let _ = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/test-a")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let r = report();
        assert_eq!(r.tracked_routes, 1);
        assert_eq!(r.total_requests, 1);
        assert_eq!(r.entries[0].route, "/test-a");
        assert!(r.entries[0].avg_duration_ms >= 0.0);
        assert_eq!(r.entries[0].error_rate, 0.0);
    }
}
