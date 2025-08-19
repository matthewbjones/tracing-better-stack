// Base integration tests for OpenTelemetry trace export functionality

use crate::wait_for_export;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tracing::{Level, debug, error, info, span, trace, warn};
use tracing_better_stack::BetterStackLayer;
use tracing_subscriber::prelude::*;
use wiremock::matchers::{bearer_token, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

/// HTTP status code for successful OTLP ingestion
const OTLP_SUCCESS_STATUS: u16 = 200;

/// HTTP status code for internal server error
const HTTP_INTERNAL_SERVER_ERROR: u16 = 500;

/// Helper to create a mock OTLP endpoint URL
fn mock_otlp_endpoint(mock_server: &MockServer) -> String {
    // Return the full endpoint URL for test configuration
    format!("{}/v1/traces", mock_server.uri())
}

/// A matcher that captures request bodies for inspection
struct OtlpBodyCaptureMatcher {
    captured: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl wiremock::Match for OtlpBodyCaptureMatcher {
    fn matches(&self, request: &Request) -> bool {
        let body = request.body.clone();
        let captured = self.captured.clone();
        tokio::spawn(async move {
            captured.lock().await.push(body);
        });
        true
    }
}

#[tokio::test]
async fn test_basic_trace_export() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-collector-secret"))
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .expect(1..) // At least one batch of traces
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-collector-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("test-service")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let root_span = span!(Level::INFO, "test_operation", request_id = "123");
        let _guard = root_span.enter();

        info!("Starting operation");
        debug!("Debug information");
        warn!("Warning message");

        {
            let child_span = span!(Level::DEBUG, "child_operation");
            let _child_guard = child_span.enter();
            info!("Child operation");
        }

        info!("Operation complete");
    });

    // Shutdown to flush traces
    guard.shutdown().await;

    // Allow time for the OTLP export to complete
    wait_for_export!();

    // Verify the mock was called
    mock_server.verify().await;
}

#[tokio::test]
async fn test_nested_spans() {
    let mock_server = MockServer::start().await;
    let captured_bodies = Arc::new(Mutex::new(Vec::new()));
    let body_matcher = OtlpBodyCaptureMatcher {
        captured: captured_bodies.clone(),
    };

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .and(body_matcher)
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("nested-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span1 = span!(Level::INFO, "level1", attr1 = "value1");
        let _guard1 = span1.enter();

        info!("Level 1 start");

        {
            let span2 = span!(Level::INFO, "level2", attr2 = "value2");
            let _guard2 = span2.enter();

            info!("Level 2 start");

            {
                let span3 = span!(Level::INFO, "level3", attr3 = "value3");
                let _guard3 = span3.enter();

                info!("Level 3 message");
            }

            info!("Level 2 end");
        }

        info!("Level 1 end");
    });

    // Shutdown to flush traces
    guard.shutdown().await;

    // Allow time for export
    wait_for_export!();

    // Verify we received trace data
    let bodies = captured_bodies.lock().await;
    assert!(!bodies.is_empty(), "Should have received OTLP trace data");
}

#[tokio::test]
async fn test_concurrent_trace_export() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .expect(1..) // Multiple batches expected from concurrent operations
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("concurrent-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    // Use with_default to ensure spans are captured
    tracing::subscriber::with_default(subscriber, || {
        // Create multiple spans to simulate concurrent operations
        for task_id in 0..5 {
            let task_span = span!(
                Level::INFO,
                "concurrent_task",
                task_id = task_id,
                task_type = "test"
            );
            let _guard = task_span.enter();

            for i in 0..3 {
                info!(iteration = i, "Task iteration for task {}", task_id);
            }
        }
    });

    // Shutdown to flush all traces
    guard.shutdown().await;

    // Allow time for export to complete
    wait_for_export!();

    mock_server.verify().await;
}

#[tokio::test]
async fn test_trace_attributes() {
    let mock_server = MockServer::start().await;
    let captured_bodies = Arc::new(Mutex::new(Vec::new()));
    let body_matcher = OtlpBodyCaptureMatcher {
        captured: captured_bodies.clone(),
    };

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .and(body_matcher)
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("attribute-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(
            Level::INFO,
            "test_span",
            string_attr = "test_value",
            int_attr = 42,
            bool_attr = true,
            float_attr = 2.5
        );
        let _guard = span.enter();

        info!(
            extra_field = "dynamic_value",
            numeric_field = 100,
            "Test message with attributes"
        );
    });

    // Shutdown to flush traces
    guard.shutdown().await;

    // Allow time for export
    wait_for_export!();

    // Verify we received trace data with attributes
    let bodies = captured_bodies.lock().await;
    assert!(!bodies.is_empty(), "Should have received OTLP trace data");

    // The actual OTLP binary format is complex, but we can at least verify
    // that some data was sent
    assert!(!bodies[0].is_empty(), "OTLP trace data should not be empty");
}

#[tokio::test]
async fn test_error_spans() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .expect(1..)
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("error-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let operation_span = span!(Level::ERROR, "failed_operation");
        let _guard = operation_span.enter();

        error!(
            error_code = "ERR_001",
            error_message = "Operation failed",
            "Critical error occurred"
        );

        {
            let recovery_span = span!(Level::WARN, "error_recovery");
            let _recovery_guard = recovery_span.enter();

            warn!("Attempting recovery");
            info!("Recovery successful");
        }
    });

    // Shutdown to flush traces
    guard.shutdown().await;

    // Allow time for export
    wait_for_export!();

    mock_server.verify().await;
}

#[tokio::test]
async fn test_trace_export_failure_handling() {
    let mock_server = MockServer::start().await;

    // Simulate OTLP endpoint failures
    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .respond_with(ResponseTemplate::new(HTTP_INTERNAL_SERVER_ERROR))
        .expect(1..) // Expect at least one attempt
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("failure-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(Level::INFO, "test_operation");
        let _guard = span.enter();

        info!("This trace export should fail");
    });

    // Shutdown - should handle the failure gracefully
    guard.shutdown().await;

    // Allow time for any retry attempts
    wait_for_export!();

    // Verify at least one attempt was made
    mock_server.verify().await;
}

#[tokio::test]
async fn test_graceful_shutdown() {
    let mock_server = MockServer::start().await;
    let shutdown_signal = Arc::new(Mutex::new(false));
    let shutdown_clone = shutdown_signal.clone();

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .respond_with(move |_req: &Request| {
            let signal = shutdown_clone.clone();
            tokio::spawn(async move {
                *signal.lock().await = true;
            });
            ResponseTemplate::new(OTLP_SUCCESS_STATUS)
        })
        .expect(1..)
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("shutdown-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(Level::INFO, "pre_shutdown_operation");
        let _guard = span.enter();

        info!("Operation before shutdown");
        warn!("This should be flushed on shutdown");
    });

    // Explicitly shutdown to flush traces
    guard.shutdown().await;

    // Wait a bit to ensure flush completed
    wait_for_export!();

    // Verify shutdown flush occurred
    assert!(
        *shutdown_signal.lock().await,
        "Shutdown flush should have occurred"
    );

    mock_server.verify().await;
}

#[tokio::test]
async fn test_custom_service_name() {
    let mock_server = MockServer::start().await;
    let captured_bodies = Arc::new(Mutex::new(Vec::new()));
    let body_matcher = OtlpBodyCaptureMatcher {
        captured: captured_bodies.clone(),
    };

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .and(body_matcher)
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .mount(&mock_server)
        .await;

    let custom_service = "my-custom-service";
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name(custom_service)
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(Level::INFO, "test_operation");
        let _guard = span.enter();

        info!("Testing custom service name");
    });

    // Shutdown to flush traces
    guard.shutdown().await;

    // Allow time for export
    wait_for_export!();

    // Verify trace data was sent
    let bodies = captured_bodies.lock().await;
    assert!(!bodies.is_empty(), "Should have received OTLP trace data");
}

#[tokio::test]
async fn test_different_span_levels() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .expect(1..)
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("level-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        // Test different span levels
        {
            let trace_span = span!(Level::TRACE, "trace_level_span");
            let _guard = trace_span.enter();
            trace!("Trace level message");
        }

        {
            let debug_span = span!(Level::DEBUG, "debug_level_span");
            let _guard = debug_span.enter();
            debug!("Debug level message");
        }

        {
            let info_span = span!(Level::INFO, "info_level_span");
            let _guard = info_span.enter();
            info!("Info level message");
        }

        {
            let warn_span = span!(Level::WARN, "warn_level_span");
            let _guard = warn_span.enter();
            warn!("Warning level message");
        }

        {
            let error_span = span!(Level::ERROR, "error_level_span");
            let _guard = error_span.enter();
            error!("Error level message");
        }
    });

    // Shutdown to flush traces
    guard.shutdown().await;

    // Allow time for export
    wait_for_export!();

    mock_server.verify().await;
}

#[tokio::test]
async fn test_span_events() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .expect(1..)
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("events-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(Level::INFO, "operation_with_events");
        let _guard = span.enter();

        info!("Operation started");

        // Simulate progress events within the span
        for i in 1..=3 {
            info!(step = i, progress_percent = i * 33, "Processing step");
            std::thread::sleep(Duration::from_millis(10));
        }

        info!(
            result = "success",
            items_processed = 100,
            "Operation completed"
        );
    });

    // Shutdown to flush traces
    guard.shutdown().await;

    // Allow more time for export with combined features
    wait_for_export!();

    mock_server.verify().await;
}

#[tokio::test]
async fn test_async_span_context() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/traces"))
        .and(bearer_token("test-secret"))
        .respond_with(ResponseTemplate::new(OTLP_SUCCESS_STATUS))
        .expect(1..)
        .mount(&mock_server)
        .await;

    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.host", "test-secret")
        .with_traces_endpoint(mock_otlp_endpoint(&mock_server))
        .service_name("async-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    // Use with_default to ensure spans are captured
    tracing::subscriber::with_default(subscriber, || {
        // Create a root span for async context
        let root_span = span!(Level::INFO, "async_root_operation");
        let _guard = root_span.enter();

        info!("Starting async operations");

        // Simulate multiple async operations with nested spans
        {
            let op1_span = span!(Level::INFO, "async_operation_1");
            let _op1_guard = op1_span.enter();
            info!("Async operation 1 executing");
            // Simulate async work
            info!("Async operation 1 complete");
        }

        {
            let op2_span = span!(Level::INFO, "async_operation_2");
            let _op2_guard = op2_span.enter();
            info!("Async operation 2 executing");
            // Simulate async work
            info!("Async operation 2 complete");
        }

        info!("All async operations complete");
    });

    // Shutdown to flush traces
    guard.shutdown().await;

    // Allow time for export to complete
    wait_for_export!();

    mock_server.verify().await;
}
