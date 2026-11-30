// ---------------------------------------------------------------------------
// OpenTelemetry setup module (C05-L42 remediation)
//
// Initialises the OTLP exporter, configures span processors, wires into
// tracing-subscriber, and provides a graceful shutdown handle.
//
// Environment variables:
//   OTEL_SERVICE_NAME            — service name (default: "grapheon-server")
//   GRAPHEON_SERVICE_NAME         — fallback service name
//   OTEL_EXPORTER_OTLP_ENDPOINT  — OTLP gRPC endpoint (default: "http://localhost:4317")
//   GRAPHEON_OTEL_ENABLED         — set to "1" to enable OTel export (disabled by default)
// ---------------------------------------------------------------------------

use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::{
    BatchConfigBuilder, BatchSpanProcessor, SdkTracerProvider,
};
use opentelemetry_otlp::WithExportConfig;
use std::time::Duration;
use tracing_subscriber::Registry;

// ---------------------------------------------------------------------------
// Shutdown guard
// ---------------------------------------------------------------------------

/// Holds the tracer provider; dropping triggers a final flush and shutdown.
pub struct OtelGuard {
    provider: Option<SdkTracerProvider>,
}

impl OtelGuard {
    fn new(provider: Option<SdkTracerProvider>) -> Self {
        Self { provider }
    }

    /// Force-flush and shut down the pipeline early.
    pub fn shutdown(&mut self) {
        if let Some(provider) = self.provider.take() {
            tracing::info!("otel: shutting down tracer provider");
            if let Err(e) = provider.shutdown() {
                tracing::warn!("otel: shutdown error: {e}");
            }
        }
    }
}

impl Drop for OtelGuard {
    fn drop(&mut self) {
        self.shutdown();
    }
}

// ---------------------------------------------------------------------------
// Initialisation
// ---------------------------------------------------------------------------

/// Initialise the OpenTelemetry pipeline and return a shutdown guard plus an
/// optional tracing-subscriber layer.
///
/// Guarded by `GRAPHEON_OTEL_ENABLED=1` to avoid sending traces from
/// development environments.  When the env var is unset or `"0"`, returns a
/// no-op guard and `None` layer, logging at debug level.
pub fn try_init_otel(
) -> (OtelGuard, Option<tracing_opentelemetry::OpenTelemetryLayer<Registry, opentelemetry_sdk::trace::Tracer>>)
{
    if std::env::var("GRAPHEON_OTEL_ENABLED").as_deref() != Ok("1") {
        tracing::debug!("otel: disabled (set GRAPHEON_OTEL_ENABLED=1 to enable)");
        return (OtelGuard::new(None), None);
    }

    let service_name = std::env::var("OTEL_SERVICE_NAME")
        .ok()
        .or_else(|| std::env::var("GRAPHEON_SERVICE_NAME").ok())
        .unwrap_or_else(|| "grapheon-server".to_string());

    let otlp_endpoint = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:4317".to_string());

    tracing::info!(
        "otel: initialising OTLP exporter — service={service_name}, endpoint={otlp_endpoint}"
    );

    // Build resource attributes.
    let resource = opentelemetry_sdk::Resource::builder_empty()
        .with_attributes([
            opentelemetry::KeyValue::new(
                opentelemetry_semantic_conventions::resource::SERVICE_NAME,
                service_name.clone(),
            ),
            opentelemetry::KeyValue::new(
                opentelemetry_semantic_conventions::resource::SERVICE_VERSION,
                env!("CARGO_PKG_VERSION"),
            ),
            opentelemetry::KeyValue::new(
                "deployment.environment",
                std::env::var("GRAPHEON_ENV").unwrap_or_else(|_| "development".to_string()),
            ),
        ])
        .build();

    // Build the OTLP span exporter.
    let otlp_exporter = match opentelemetry_otlp::SpanExporter::builder()
        .with_tonic()
        .with_endpoint(&otlp_endpoint)
        .build()
    {
        Ok(exporter) => exporter,
        Err(e) => {
            tracing::warn!("otel: failed to create OTLP exporter: {e}; traces disabled");
            return (OtelGuard::new(None), None);
        }
    };

    // Batch span processor configuration.
    let batch_config = BatchConfigBuilder::default()
        .with_max_queue_size(2048)
        .with_max_export_batch_size(512)
        .with_scheduled_delay(Duration::from_secs(5))
        .build();
    let batch_processor = BatchSpanProcessor::builder(otlp_exporter)
        .with_batch_config(batch_config)
        .build();

    // Build the tracer provider.
    let provider = SdkTracerProvider::builder()
        .with_span_processor(batch_processor)
        .with_resource(resource)
        .build();

    // Register the global tracer provider so `opentelemetry::global::tracer()`
    // works for code that doesn't have a direct reference.
    opentelemetry::global::set_tracer_provider(provider.clone());

    // Create the tracer directly from the SDK provider for the tracing layer.
    let tracer: opentelemetry_sdk::trace::Tracer = provider.tracer("grapheon-server");
    let layer = tracing_opentelemetry::layer().with_tracer(tracer);

    tracing::info!("otel: tracer provider registered");

    (OtelGuard::new(Some(provider)), Some(layer))
}
