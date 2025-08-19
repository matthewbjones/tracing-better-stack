// Configuration and setup tests for OpenTelemetry trace export functionality
// These tests verify that the trace layer can be properly configured and initialized

#[cfg(all(logs_enabled, traces_enabled))]
use std::time::Duration;
use tracing::{Level, info, span};
use tracing_better_stack::BetterStackLayer;
use tracing_subscriber::prelude::*;

#[test]
fn test_traces_config_creation() {
    // Test that we can create a traces configuration
    let config = BetterStackLayer::builder()
        .enable_traces("otel.logs.betterstack.com", "test-secret")
        .service_name("test-service")
        .build();

    // Verify the configuration was created (the build() returns a tuple)
    let (_layer, _guard) = config;
}

#[test]
fn test_traces_config_with_custom_service_name() {
    // Test configuration with custom service name
    let (_layer, _guard) = BetterStackLayer::builder()
        .enable_traces("otel.logs.betterstack.com", "test-secret")
        .service_name("my-custom-service")
        .build();
}

#[test]
fn test_traces_config_with_default_service_name() {
    // Test configuration without explicit service name (should use default)
    let (_layer, _guard) = BetterStackLayer::builder()
        .enable_traces("otel.logs.betterstack.com", "test-secret")
        .build();
}

#[test]
#[cfg(logs_enabled)]
fn test_combined_logs_and_traces_config() {
    // Test that we can configure both logs and traces together
    let (_layer, _guard) = BetterStackLayer::builder()
        .enable_logs("logs.betterstack.com", "log-token")
        .enable_traces("otel.logs.betterstack.com", "trace-secret")
        .service_name("combined-service")
        .batch_size(100)
        .batch_timeout(Duration::from_secs(5))
        .build();
}

#[test]
fn test_traces_layer_can_be_registered() {
    // Test that the traces layer can be registered with a subscriber
    let (layer, _guard) = BetterStackLayer::builder()
        .enable_traces("otel.logs.betterstack.com", "test-secret")
        .service_name("registration-test")
        .build();

    // This should not panic
    let _subscriber = tracing_subscriber::registry().with(layer);
}

#[tokio::test]
async fn test_traces_layer_with_spans() {
    // Test that we can create spans with the traces layer
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("otel.logs.betterstack.com", "test-secret")
        .service_name("span-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    // Use the subscriber to create some spans
    tracing::subscriber::with_default(subscriber, || {
        let root_span = span!(Level::INFO, "test_root");
        let _guard = root_span.enter();

        info!("Test message in span");

        {
            let child_span = span!(Level::DEBUG, "test_child");
            let _child_guard = child_span.enter();
            info!("Child span message");
        }
    });

    // Clean shutdown
    guard.shutdown().await;
}

#[tokio::test]
async fn test_traces_layer_with_attributes() {
    // Test that spans can have attributes
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("otel.logs.betterstack.com", "test-secret")
        .service_name("attribute-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(
            Level::INFO,
            "test_span",
            user_id = 123,
            request_id = "req-456",
            is_test = true,
            score = 98.5
        );
        let _guard = span.enter();

        info!(extra_field = "dynamic", "Message with attributes");
    });

    // Clean shutdown
    guard.shutdown().await;
}

#[tokio::test]
async fn test_traces_guard_shutdown() {
    // Test that the guard can be properly shutdown
    let (_layer, guard) = BetterStackLayer::builder()
        .enable_traces("otel.logs.betterstack.com", "test-secret")
        .service_name("shutdown-test")
        .build();

    // This should not panic or hang
    guard.shutdown().await;
}

#[test]
fn test_traces_config_with_empty_host() {
    // Test configuration with empty host (should still build)
    let (_layer, _guard) = BetterStackLayer::builder()
        .enable_traces("", "test-secret")
        .service_name("empty-host-test")
        .build();
}

#[test]
fn test_traces_config_with_empty_secret() {
    // Test configuration with empty secret (should still build)
    let (_layer, _guard) = BetterStackLayer::builder()
        .enable_traces("otel.logs.betterstack.com", "")
        .service_name("empty-secret-test")
        .build();
}

#[test]
fn test_traces_config_with_various_hosts() {
    // Test with various host formats
    let hosts = vec![
        "localhost:4318",
        "otel.logs.betterstack.com",
        "192.168.1.1:4318",
        "custom-collector.example.com",
    ];

    for host in hosts {
        let (_layer, _guard) = BetterStackLayer::builder()
            .enable_traces(host, "test-secret")
            .service_name("host-format-test")
            .build();
    }
}

#[tokio::test]
async fn test_multiple_traces_layers() {
    // Test that we can create multiple independent trace layers
    let (layer1, guard1) = BetterStackLayer::builder()
        .enable_traces("otel1.betterstack.com", "secret1")
        .service_name("service1")
        .build();

    let (layer2, guard2) = BetterStackLayer::builder()
        .enable_traces("otel2.betterstack.com", "secret2")
        .service_name("service2")
        .build();

    // Both layers should be independent
    let _subscriber1 = tracing_subscriber::registry().with(layer1);
    let _subscriber2 = tracing_subscriber::registry().with(layer2);

    // Both guards should shutdown cleanly
    guard1.shutdown().await;
    guard2.shutdown().await;
}
