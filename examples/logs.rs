//! Example demonstrating log ingestion with Better Stack.
//!
//! This example shows how to send structured logs to Better Stack using
//! either JSON or MessagePack format (depending on your feature flags).
//!
//! To run this example:
//! ```bash
//! BETTER_STACK_INGESTING_HOST=your-host.betterstackdata.com \
//! BETTER_STACK_SOURCE_TOKEN=your-source-token \
//! cargo run --features logs-messagepack --example logs
//! ```

#[cfg(not(logs_enabled))]
fn main() {
    eprintln!(
        "This example requires either the 'logs-json' or 'logs-messagepack' feature to be enabled."
    );
    eprintln!("Try running with: cargo run --features logs-messagepack --example logs");
}

#[cfg(logs_enabled)]
use std::time::Duration;
#[cfg(logs_enabled)]
use tracing::{Level, error, info, instrument, span, warn};
#[cfg(logs_enabled)]
use tracing_better_stack::BetterStackLayer;
#[cfg(logs_enabled)]
use tracing_subscriber::prelude::*;

#[cfg(logs_enabled)]
#[tokio::main]
async fn main() {
    // Get configuration from environment variables
    let ingesting_host = std::env::var("BETTER_STACK_INGESTING_HOST")
        .expect("BETTER_STACK_INGESTING_HOST must be set");

    let source_token =
        std::env::var("BETTER_STACK_SOURCE_TOKEN").expect("BETTER_STACK_SOURCE_TOKEN must be set");

    println!("🚀 Starting Better Stack logs example");
    println!("📡 Sending logs to: {}", ingesting_host);
    println!();

    // Create the Better Stack layer for logs
    let (better_stack_layer, guard) = BetterStackLayer::builder()
        .enable_logs(ingesting_host, source_token)
        .batch_size(10) // Send logs in batches of 10
        .batch_timeout(Duration::from_secs(2)) // Or every 2 seconds
        .include_location(true) // Include file/line info
        .include_spans(true) // Include span context
        .build();

    // Initialize tracing with Better Stack and console output
    tracing_subscriber::registry()
        .with(better_stack_layer)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .compact(),
        )
        .init();

    // Simple log messages at different levels
    info!("Application started successfully");
    warn!("This is a warning message");
    error!("This is an error message (but not a real error!)");

    // Structured logging with fields
    info!(
        user_id = 123,
        action = "login",
        ip_address = "192.168.1.1",
        "User logged in"
    );

    // Using spans for context
    let span = span!(Level::INFO, "user_operation", user_id = 456);
    let _enter = span.enter();

    info!("Starting operation");
    process_user_data(456).await;
    info!("Operation completed");

    drop(_enter); // End the span

    // Demonstrate error logging with context
    error!(
        error_code = "DB_TIMEOUT",
        retry_count = 3,
        max_retries = 5,
        "Database connection timeout"
    );

    // Multiple operations in a trace
    let request_span = span!(
        Level::INFO,
        "http_request",
        method = "GET",
        path = "/api/users",
        request_id = "req-789"
    );

    let _guard = request_span.enter();
    info!("Handling HTTP request");

    // Nested span
    {
        let db_span = span!(
            Level::DEBUG,
            "database_query",
            query = "SELECT * FROM users"
        );
        let _db_guard = db_span.enter();
        info!("Executing database query");
        // Simulate database query time
        tokio::time::sleep(Duration::from_millis(50)).await;
        info!(rows_returned = 42, "Query completed");
    }

    info!(status_code = 200, "Request completed successfully");

    println!();
    println!("✅ Example completed!");
    println!("📊 Check your Better Stack dashboard for the logs");
    println!("   Note: Logs are automatically correlated with trace_id and span_id");

    // IMPORTANT: Explicitly shutdown to flush all logs
    println!("📝 Shutting down and flushing logs...");
    guard.shutdown().await;
    println!("✨ All logs flushed successfully!");
}

#[cfg(logs_enabled)]
#[instrument]
async fn process_user_data(user_id: u64) {
    info!("Processing user data");

    // Simulate some work
    tokio::time::sleep(Duration::from_millis(100)).await;

    warn!(user_id, items_processed = 25, "Slow processing detected");

    info!("User data processed successfully");
}
