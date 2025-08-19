//! Example demonstrating trace export to Better Stack via OTLP.
//!
//! This example shows how to send distributed traces to Better Stack using
//! the OpenTelemetry Protocol (OTLP). Traces provide waterfall visualization
//! of operations with timing and parent-child relationships.
//!
//! To run this example:
//! ```bash
//! BETTER_STACK_COLLECTOR_SINK_HOST=otlp.betterstackdata.com \
//! BETTER_STACK_COLLECTOR_SECRET=your-collector-secret \
//! cargo run --features traces --example traces
//! ```

#[cfg(traces_enabled)]
use std::time::Duration;
#[cfg(traces_enabled)]
use tracing::{Level, info, instrument, span, warn};
#[cfg(traces_enabled)]
use tracing_better_stack::BetterStackLayer;
#[cfg(traces_enabled)]
use tracing_subscriber::prelude::*;

#[tokio::main]
async fn main() {
    // Get configuration from environment variables
    let collector_host = std::env::var("BETTER_STACK_COLLECTOR_SINK_HOST")
        .expect("BETTER_STACK_COLLECTOR_SINK_HOST must be set");

    #[cfg(traces_enabled)]
    let collector_secret = std::env::var("BETTER_STACK_COLLECTOR_SECRET")
        .expect("BETTER_STACK_COLLECTOR_SECRET must be set");

    println!("🚀 Starting Better Stack traces example");
    println!("📡 Sending traces to: {}", collector_host);
    println!();

    // Create the Better Stack layer for traces only
    #[cfg(traces_enabled)]
    let (better_stack_layer, guard) = BetterStackLayer::builder()
        .enable_traces(collector_host, collector_secret)
        .service_name("traces-demo") // Custom service name (defaults to crate name)
        .build();

    #[cfg(not(traces_enabled))]
    {
        eprintln!("This example requires the 'traces' feature to be enabled.");
        eprintln!("Run with: cargo run --features traces --example traces");
        return;
    }

    #[cfg(traces_enabled)]
    {
        // Initialize tracing with Better Stack and console output
        tracing_subscriber::registry()
            .with(better_stack_layer)
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(false)
                    .compact(),
            )
            .init();

        // Create a root span for the entire operation
        let root_span = span!(
            Level::INFO,
            "example_application",
            version = "1.0.0",
            environment = "demo"
        );
        let _root_guard = root_span.enter();

        info!("Application started - beginning trace example");

        // Simulate a user request with nested operations
        {
            let request_span = span!(
                Level::INFO,
                "user_request",
                request_id = "req-456",
                user_id = 789,
                endpoint = "/api/process"
            );

            let _request_guard = request_span.enter();
            info!("Processing user request");

            // First operation: validate request
            {
                let validate_span = span!(Level::DEBUG, "validate_request");
                let _validate_guard = validate_span.enter();
                info!("Validating request parameters");
                // Simulate validation time
                tokio::time::sleep(Duration::from_millis(50)).await;
                info!("Request validation completed");
            }

            // Second operation: process data
            process_data().await;

            // Third operation: save results
            {
                let save_span = span!(
                    Level::DEBUG,
                    "save_results",
                    table = "user_results",
                    records = 5
                );
                let _save_guard = save_span.enter();
                info!("Saving processing results");
                // Simulate save operation
                tokio::time::sleep(Duration::from_millis(30)).await;
                info!(records_saved = 5, "Results saved successfully");
            }

            info!(
                status_code = 200,
                response_time_ms = 180,
                "Request completed"
            );
        }

        // Simulate background tasks running concurrently
        let mut handles = vec![];

        for i in 1..=3 {
            let handle = tokio::spawn(async move {
                let task_span = span!(
                    Level::INFO,
                    "background_task",
                    task_id = i,
                    task_type = "cleanup"
                );
                let _task_guard = task_span.enter();

                info!("Starting background task");
                // Simulate varying task durations
                tokio::time::sleep(Duration::from_millis(100 + i * 25)).await;
                warn!(
                    items_processed = i * 10,
                    "Task processing slower than expected"
                );
                info!("Background task completed");
            });
            handles.push(handle);
        }

        // Wait for all background tasks
        for handle in handles {
            handle.await.unwrap();
        }

        // Demonstrate error tracing
        {
            let error_span = span!(
                Level::ERROR,
                "error_scenario",
                operation = "external_api_call",
                retry_attempt = 1
            );
            let _error_guard = error_span.enter();

            info!("Attempting external API call");
            // Simulate API call latency
            tokio::time::sleep(Duration::from_millis(75)).await;
            warn!(
                error_code = "TIMEOUT",
                timeout_ms = 5000,
                "External API call failed - timeout"
            );
        }

        info!("All operations completed");

        println!();
        println!("✅ Example completed!");
        println!("📊 Check your Better Stack dashboard for the traces");
        println!("   Look for waterfall charts showing span relationships and timing");

        // IMPORTANT: Explicitly shutdown to flush all traces
        println!("📝 Shutting down and flushing traces...");
        guard.shutdown().await;
        println!("✨ All traces flushed successfully!");
    }
}

#[cfg(traces_enabled)]
#[instrument]
async fn process_data() {
    info!("Beginning data processing");

    // Simulate fetching data
    {
        let fetch_span = span!(
            Level::DEBUG,
            "fetch_data",
            source = "database",
            query_type = "SELECT"
        );
        let _fetch_guard = fetch_span.enter();
        info!("Fetching data from database");
        // Simulate database fetch
        tokio::time::sleep(Duration::from_millis(80)).await;
        info!(rows_fetched = 150, "Data fetch completed");
    }

    // Simulate processing the data
    {
        let process_span = span!(Level::DEBUG, "transform_data");
        let _process_guard = process_span.enter();
        info!("Transforming data");
        // Simulate data transformation
        tokio::time::sleep(Duration::from_millis(120)).await;
        warn!(slow_operations = 3, "Some transformations were slow");
        info!("Data transformation completed");
    }

    info!("Data processing finished");
}
