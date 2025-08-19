//! Example demonstrating both logs and traces sent to Better Stack.
//!
//! This example shows how to use both log ingestion and trace export together.
//! Logs will be automatically correlated with traces via trace_id and span_id,
//! providing complete observability with both structured logs and distributed traces.
//!
//! To run this example:
//! ```bash
//! BETTER_STACK_INGESTING_HOST=your-host.betterstackdata.com \
//! BETTER_STACK_SOURCE_TOKEN=your-source-token \
//! BETTER_STACK_COLLECTOR_SINK_HOST=otlp.betterstackdata.com \
//! BETTER_STACK_COLLECTOR_SECRET=your-collector-secret \
//! cargo run --features logs-messagepack,traces --example logs_and_traces
//! ```

#[cfg(not(all(logs_enabled, traces_enabled)))]
fn main() {
    eprintln!("This example requires both log and trace features to be enabled.");
    eprintln!(
        "Try running with: cargo run --features logs-messagepack,traces --example logs_and_traces"
    );
    eprintln!("Or: cargo run --features logs-json,traces --example logs_and_traces");
}

#[cfg(all(logs_enabled, traces_enabled))]
use std::time::Duration;
#[cfg(all(logs_enabled, traces_enabled))]
use tracing::{Level, error, info, instrument, span, warn};
#[cfg(all(logs_enabled, traces_enabled))]
use tracing_better_stack::BetterStackLayer;
#[cfg(all(logs_enabled, traces_enabled))]
use tracing_subscriber::prelude::*;

#[cfg(all(logs_enabled, traces_enabled))]
#[tokio::main]
async fn main() {
    // Get configuration from environment variables
    let ingesting_host = std::env::var("BETTER_STACK_INGESTING_HOST")
        .expect("BETTER_STACK_INGESTING_HOST must be set");

    let source_token =
        std::env::var("BETTER_STACK_SOURCE_TOKEN").expect("BETTER_STACK_SOURCE_TOKEN must be set");

    let collector_host = std::env::var("BETTER_STACK_COLLECTOR_SINK_HOST")
        .expect("BETTER_STACK_COLLECTOR_SINK_HOST must be set");

    let collector_secret = std::env::var("BETTER_STACK_COLLECTOR_SECRET")
        .expect("BETTER_STACK_COLLECTOR_SECRET must be set");

    println!("🚀 Starting Better Stack logs + traces example");
    println!("📊 Sending logs to: {}", ingesting_host);
    println!("📡 Sending traces to: {}", collector_host);
    println!("🔗 Logs will be automatically correlated with traces");
    println!();

    // Create the Better Stack layer
    let (better_stack_layer, guard) = BetterStackLayer::builder()
        .enable_logs(ingesting_host, source_token)
        .batch_size(5) // Smaller batches for demo
        .batch_timeout(Duration::from_secs(1)) // Faster batching for demo
        .include_location(true) // Include file/line info in logs
        .include_spans(true) // Include span context in logs
        .enable_traces(collector_host, collector_secret)
        .service_name("ecommerce-api") // Custom service name for traces
        .build();

    #[cfg(not(traces_enabled))]
    let (better_stack_layer, guard) = BetterStackLayer::builder()
        .enable_logs(ingesting_host, source_token)
        .batch_size(5) // Smaller batches for demo
        .batch_timeout(Duration::from_secs(1)) // Faster batching for demo
        .include_location(true) // Include file/line info in logs
        .include_spans(true) // Include span context in logs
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

    info!("🎯 Application started with full observability enabled");

    // Simulate an e-commerce order processing workflow
    {
        let order_span = span!(
            Level::INFO,
            "process_order",
            order_id = "ord-12345",
            customer_id = 987,
            total_amount = 49.99
        );

        let _order_guard = order_span.enter();
        info!(
            order_id = "ord-12345",
            customer_id = 987,
            "New order received"
        );

        // Step 1: Validate order
        validate_order().await;

        // Step 2: Check inventory
        {
            let inventory_span = span!(Level::DEBUG, "check_inventory", product_id = "prod-789");
            let _inventory_guard = inventory_span.enter();

            info!("Checking product inventory");
            // Simulate inventory check
            tokio::time::sleep(Duration::from_millis(75)).await;

            warn!(
                product_id = "prod-789",
                stock_level = 5,
                requested_quantity = 2,
                "Low stock warning"
            );

            info!(available = true, "Inventory check passed");
        }

        // Step 3: Process payment
        {
            let payment_span = span!(
                Level::INFO,
                "process_payment",
                payment_method = "credit_card",
                amount = 49.99
            );
            let _payment_guard = payment_span.enter();

            info!(
                payment_method = "credit_card",
                amount = 49.99,
                currency = "USD",
                "Processing payment"
            );

            // Simulate payment processing
            tokio::time::sleep(Duration::from_millis(150)).await;

            info!(
                transaction_id = "txn-abc123",
                status = "approved",
                "Payment processed successfully"
            );
        }

        // Step 4: Update inventory and fulfill order
        {
            let fulfill_span = span!(Level::DEBUG, "fulfill_order");
            let _fulfill_guard = fulfill_span.enter();

            info!("Updating inventory and preparing shipment");
            // Simulate inventory update and shipment prep
            tokio::time::sleep(Duration::from_millis(100)).await;

            info!(
                shipment_id = "ship-xyz789",
                carrier = "FastShip",
                tracking_number = "FS123456789",
                "Order fulfilled and ready for shipment"
            );
        }

        info!(
            order_id = "ord-12345",
            status = "completed",
            processing_time_ms = 325,
            "Order processing completed successfully"
        );
    }

    // Simulate some background processing tasks
    info!("🔄 Starting background maintenance tasks");

    let cleanup_task = tokio::spawn(async {
        let cleanup_span = span!(Level::INFO, "cleanup_task", task_type = "cache_cleanup");
        let _cleanup_guard = cleanup_span.enter();

        info!("Running cache cleanup task");
        // Simulate cache cleanup operations
        tokio::time::sleep(Duration::from_millis(200)).await;
        info!(
            items_cleaned = 47,
            cache_size_mb = 128,
            "Cache cleanup completed"
        );
    });

    let metrics_task = tokio::spawn(async {
        let metrics_span = span!(Level::DEBUG, "metrics_collection", interval = "5m");
        let _metrics_guard = metrics_span.enter();

        info!("Collecting application metrics");
        // Simulate metrics collection
        tokio::time::sleep(Duration::from_millis(150)).await;
        info!(
            cpu_usage = 23.5,
            memory_usage_mb = 512,
            active_connections = 15,
            "Metrics collection completed"
        );
    });

    // Wait for background tasks
    let _ = tokio::join!(cleanup_task, metrics_task);

    // Simulate an error scenario
    {
        let error_span = span!(
            Level::ERROR,
            "error_handling",
            operation = "database_connection",
            retry_count = 0
        );
        let _error_guard = error_span.enter();

        info!("Attempting database operation");
        // Simulate initial database attempt
        tokio::time::sleep(Duration::from_millis(50)).await;

        error!(
            error_type = "connection_timeout",
            database = "orders_db",
            timeout_ms = 5000,
            will_retry = true,
            "Database connection failed - will retry with backoff"
        );

        // Simulate retry delay
        tokio::time::sleep(Duration::from_millis(100)).await;
        info!("Retry successful - database connection restored");
    }

    info!("✅ All operations completed - application ready");

    println!();
    println!("🎉 Example completed!");
    println!("📊 Check your Better Stack dashboard for both:");
    println!("   • Logs in the Logs section (with trace correlation)");
    println!("   • Traces in the Traces section (with waterfall charts)");
    println!("   • Notice how logs contain trace_id and span_id for correlation");

    // IMPORTANT: Explicitly shutdown to flush all logs and traces
    println!("📝 Shutting down and flushing all data...");
    guard.shutdown().await;
    println!("✨ All logs and traces flushed successfully!");
}

#[cfg(all(logs_enabled, traces_enabled))]
#[instrument]
async fn validate_order() {
    info!("Validating order details");

    // Simulate validation checks
    tokio::time::sleep(Duration::from_millis(50)).await;

    info!(
        shipping_address_valid = true,
        billing_address_valid = true,
        customer_verified = true,
        "Order validation completed"
    );
}
