use opentelemetry::KeyValue;
use opentelemetry::trace::{TraceError, TracerProvider};
use opentelemetry_otlp::{Protocol, SpanExporter, WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::trace::Sampler;
use std::collections::HashMap;
use std::time::Duration;
use tracing_opentelemetry::OpenTelemetryLayer;

use crate::config::TracesConfig;

/// Creates an OpenTelemetry tracing layer that exports spans to Better Stack via OTLP.
///
/// This layer sends actual distributed traces (not logs) to Better Stack's OTLP endpoint,
/// allowing for trace visualization with waterfall charts and span relationships.
///
/// Returns an error if there's an issue creating the layer, and the provider that should be stored.
pub(crate) fn create_otlp_layer<S>(
    traces_config: &TracesConfig,
) -> Result<
    (
        OpenTelemetryLayer<S, opentelemetry_sdk::trace::Tracer>,
        opentelemetry_sdk::trace::SdkTracerProvider,
    ),
    TraceError,
>
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    let endpoint = &traces_config.collector_endpoint;
    let collector_secret = &traces_config.collector_secret;

    // Build the OTLP exporter with HTTP protocol
    let mut headers = HashMap::new();
    headers.insert(
        "Authorization".to_string(),
        format!("Bearer {}", collector_secret),
    );

    eprintln!("Creating OTLP exporter with endpoint: {}", endpoint);
    eprintln!(
        "Using collector secret: {}...",
        &collector_secret[..8.min(collector_secret.len())]
    );

    let exporter = SpanExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .with_endpoint(endpoint)
        .with_timeout(Duration::from_secs(30))
        .with_headers(headers)
        .build()?;

    // Create resource with service name
    let resource = Resource::builder()
        .with_attribute(KeyValue::new(
            "service.name",
            traces_config.service_name.clone(),
        ))
        .build();

    // Build the trace provider with batch processor
    // Note: In SDK 0.28, batch configuration is handled internally
    // The batch processor will send spans periodically (every ~5 seconds by default)
    // We'll rely on proper shutdown to flush all spans
    let provider = opentelemetry_sdk::trace::SdkTracerProvider::builder()
        .with_sampler(Sampler::AlwaysOn)
        .with_resource(resource)
        .with_batch_exporter(exporter)
        .build();

    // Get a tracer from the provider
    let tracer = provider.tracer(traces_config.service_name.clone());

    // Create the OpenTelemetry layer
    eprintln!("OTLP layer created successfully");
    Ok((tracing_opentelemetry::layer().with_tracer(tracer), provider))
}

/// Shuts down an OpenTelemetry trace provider.
///
/// This is called during layer shutdown to properly flush and close the trace exporter.
pub(crate) fn shutdown_tracer_provider(provider: opentelemetry_sdk::trace::SdkTracerProvider) {
    eprintln!("Shutting down OTLP tracer provider...");

    // First force flush all pending spans to ensure they're exported
    if let Err(e) = provider.force_flush() {
        eprintln!("Error force flushing tracer provider: {:?}", e);
    }

    // Then shut down the exporter
    if let Err(e) = provider.shutdown() {
        eprintln!("Error shutting down tracer provider: {:?}", e);
    } else {
        eprintln!("OTLP tracer provider shut down successfully");
    }
}
