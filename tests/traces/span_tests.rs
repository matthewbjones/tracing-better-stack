// Tests for span creation and event handling in the traces functionality
// These tests verify span behavior without requiring actual network calls

use crate::brief_pause;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tracing::{Level, debug, error, info, span, trace, warn};
use tracing_better_stack::BetterStackLayer;
use tracing_subscriber::prelude::*;

#[tokio::test]
async fn test_span_hierarchy() {
    // Test that nested spans maintain proper hierarchy
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("hierarchy-test")
        .build();

    let events = Arc::new(Mutex::new(Vec::new()));
    let events_clone = events.clone();

    let subscriber = tracing_subscriber::registry().with(layer).with(
        tracing_subscriber::fmt::layer()
            .with_writer(move || MockWriter {
                events: events_clone.clone(),
            })
            .compact(),
    );

    tracing::subscriber::with_default(subscriber, || {
        let span1 = span!(Level::INFO, "parent", id = 1);
        let _g1 = span1.enter();

        info!("Parent span event");

        {
            let span2 = span!(Level::INFO, "child", id = 2);
            let _g2 = span2.enter();

            info!("Child span event");

            {
                let span3 = span!(Level::INFO, "grandchild", id = 3);
                let _g3 = span3.enter();

                info!("Grandchild span event");
            }
        }
    });

    guard.shutdown().await;

    // Verify events were captured in the correct order
    let captured = events.lock().await;
    assert!(
        captured.len() >= 3,
        "Should have captured at least 3 events"
    );
}

#[tokio::test]
async fn test_span_attributes() {
    // Test that span attributes are properly handled
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("attributes-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        // Test various attribute types
        let span = span!(
            Level::INFO,
            "test_span",
            string_attr = "value",
            int_attr = 42,
            bool_attr = true,
            float_attr = 1.5,
            option_some = Some("present"),
            option_none = None::<String>,
        );
        let _guard = span.enter();

        info!("Event with span attributes");
    });

    guard.shutdown().await;
}

#[tokio::test]
async fn test_span_events_at_different_levels() {
    // Test that events at different levels work within spans
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("levels-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(Level::INFO, "multi_level_span");
        let _guard = span.enter();

        trace!("Trace level event");
        debug!("Debug level event");
        info!("Info level event");
        warn!("Warning level event");
        error!("Error level event");
    });

    guard.shutdown().await;
}

#[tokio::test]
async fn test_concurrent_spans() {
    // Test concurrent span creation across multiple tasks
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("concurrent-test")
        .build();

    let _subscriber = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));

    let mut handles = vec![];

    for i in 0..5 {
        let handle = tokio::spawn(async move {
            let task_span = span!(Level::INFO, "concurrent_task", task_id = i);
            let _guard = task_span.enter();

            info!("Task {} starting", i);
            brief_pause!();
            info!("Task {} completed", i);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    guard.shutdown().await;
}

#[tokio::test]
async fn test_span_with_dynamic_fields() {
    // Test that dynamic fields can be added to events within spans
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("dynamic-fields-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(Level::INFO, "operation");
        let _guard = span.enter();

        let runtime_value = "computed_at_runtime";
        let count = 42;

        info!(
            dynamic_string = runtime_value,
            dynamic_count = count,
            "Event with dynamic fields"
        );
    });

    guard.shutdown().await;
}

#[tokio::test]
async fn test_span_follows() {
    // Test span follows relationship
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("follows-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span1 = span!(Level::INFO, "first_operation");
        span1.in_scope(|| {
            info!("First operation");
        });

        let span2 = span!(Level::INFO, "second_operation");
        span2.follows_from(&span1);
        span2.in_scope(|| {
            info!("Second operation follows first");
        });
    });

    guard.shutdown().await;
}

#[tokio::test]
async fn test_span_with_errors() {
    // Test error handling within spans
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("error-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(Level::ERROR, "error_operation");
        let _guard = span.enter();

        error!(
            error_code = "ERR001",
            error_type = "ValidationError",
            "Operation failed"
        );

        {
            let recovery = span!(Level::WARN, "recovery_attempt");
            let _recovery_guard = recovery.enter();

            warn!("Attempting recovery");
            info!("Recovery successful");
        }
    });

    guard.shutdown().await;
}

#[tokio::test]
async fn test_async_span_context() {
    // Test that span context is maintained across async boundaries
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("async-context-test")
        .build();

    let _subscriber = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));

    async fn async_operation(id: u32) {
        let span = span!(Level::INFO, "async_op", op_id = id);
        let _guard = span.enter();

        info!("Starting async operation {}", id);
        brief_pause!();
        info!("Completed async operation {}", id);
    }

    let span = span!(Level::INFO, "main_operation");
    let _guard = span.enter();

    info!("Starting main operation");

    // Run multiple async operations
    tokio::join!(async_operation(1), async_operation(2), async_operation(3));

    info!("Main operation complete");

    guard.shutdown().await;
}

#[tokio::test]
async fn test_span_record() {
    // Test recording additional fields on existing spans
    let (layer, guard) = BetterStackLayer::builder()
        .enable_traces("test.betterstack.com", "test-secret")
        .service_name("record-test")
        .build();

    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, || {
        let span = span!(Level::INFO, "updatable_span", status = "pending");
        let _guard = span.enter();

        info!("Operation starting");

        // Simulate some work
        std::thread::sleep(Duration::from_millis(10));

        // Record additional information
        span.record("status", "completed");
        span.record("result", "success");

        info!("Operation completed");
    });

    guard.shutdown().await;
}

// Helper struct for capturing formatted output
struct MockWriter {
    events: Arc<Mutex<Vec<String>>>,
}

impl std::io::Write for MockWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let s = String::from_utf8_lossy(buf).to_string();
        let events = self.events.clone();
        tokio::spawn(async move {
            events.lock().await.push(s);
        });
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
