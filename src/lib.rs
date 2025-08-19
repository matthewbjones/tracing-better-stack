//! A [`tracing-subscriber`](https://github.com/tokio-rs/tracing) layer for sending logs to [Better Stack](https://betterstack.com).
//!
//! This crate provides a seamless integration between Rust's `tracing` ecosystem and Better Stack's
//! log management platform. It automatically collects, batches, and sends your application logs
//! to Better Stack for centralized logging, monitoring, and analysis.
//!
//! # Features
//!
//! - **🚀 Asynchronous & Non-blocking**: Logs are sent in background tasks without blocking your application
//! - **📦 Automatic Batching**: Efficiently batches logs to minimize HTTP requests and improve performance
//! - **🔄 Retry Logic**: Built-in exponential backoff retry mechanism for handling transient failures
//! - **🎯 Structured Logging**: Full support for structured fields, span context, and nested spans
//! - **⚡ Lazy Initialization**: Gracefully handles tokio runtime initialization and shutdown
//! - **🛡️ Production Ready**: Comprehensive error handling with fail-open behavior to never crash your app
//! - **🗜️ Multiple Formats**: Choose between JSON and MessagePack serialization formats
//! - **📊 OpenTelemetry Tracing**: Optional OTLP trace export for distributed tracing (Beta)
//!
//! # Quick Start
//!
//! ```no_run
//! # #[cfg(logs_enabled)] {
//! use tracing::{info, error};
//! use tracing_better_stack::BetterStackLayer;
//! use tracing_subscriber::prelude::*;
//!
//! #[tokio::main]
//! async fn main() {
//!     // Configure Better Stack layer with your ingesting host and source token
//!     // Get these from https://logs.betterstack.com/
//!     let (layer, _guard) = BetterStackLayer::builder()
//!         .enable_logs("s1234567.us-east-9.betterstackdata.com", "your-source-token")
//!         .build();
//!
//!     // IMPORTANT: The guard must be kept alive for the duration of the program.
//!     // It will flush remaining logs on drop, but explicit shutdown is recommended.
//!
//!     // Initialize tracing with the Better Stack layer
//!     tracing_subscriber::registry()
//!         .with(layer)
//!         .init();
//!
//!     // Your logs are now being sent to Better Stack!
//!     info!(user_id = 123, "User logged in");
//!     error!(error = "Connection timeout", "Failed to connect to database");
//!     
//!     // Optional: Explicitly flush remaining logs (recommended for async runtimes)
//!     // _guard.shutdown().await;
//! }
//! # }
//! ```
//!
//! # Serialization Formats
//!
//! Better Stack supports both JSON and MessagePack formats. This crate provides both via
//! mutually exclusive feature flags:
//!
//! ## MessagePack (Default)
//!
//! MessagePack is a binary serialization format that's more compact and efficient than JSON:
//!
//! ```toml
//! [dependencies]
//! tracing-better-stack = "0.1"  # Uses MessagePack by default
//! ```
//!
//! ## JSON
//!
//! JSON is human-readable and useful for debugging:
//!
//! ```toml
//! [dependencies]
//! tracing-better-stack = { version = "0.1", default-features = false, features = ["json"] }
//! ```
//!
//! # Configuration
//!
//! The [`BetterStackConfig`] builder provides extensive configuration options:
//!
//! ```no_run
//! # #[cfg(logs_enabled)] {
//! use std::time::Duration;
//! use tracing_better_stack::BetterStackLayer;
//!
//! // Note: The guard variable name must not be `_` to prevent immediate drop.
//! // This follows the same pattern as tracing_appender::non_blocking.
//! let (layer, guard) = BetterStackLayer::builder()
//!     .enable_logs("s1234567.us-east-9.betterstackdata.com", "your-source-token")
//!     .batch_size(200)                                 // Max events per batch
//!     .batch_timeout(Duration::from_secs(10))          // Max time between batches
//!     .max_retries(5)                                  // Retry attempts on failure
//!     .initial_retry_delay(Duration::from_millis(200)) // Initial backoff delay
//!     .max_retry_delay(Duration::from_secs(30))        // Maximum backoff delay
//!     .include_location(true)                          // Include file/line info
//!     .include_spans(true)                             // Include span context
//!     .build();
//!
//! // Keep guard alive or explicitly shut down before program exit
//! // guard.shutdown().await;
//! # }
//! ```
//!
//! # Structured Logging
//!
//! Take full advantage of tracing's structured logging capabilities:
//!
//! ```
//! use tracing::{info, instrument, warn};
//!
//! #[instrument(fields(request_id = %request_id))]
//! fn process_order(order_id: u64, request_id: &str) {
//!     info!(
//!         order_id,
//!         status = "processing",
//!         amount = 99.99,
//!         currency = "USD",
//!         "Processing payment for order"
//!     );
//!     
//!     // Nested spans are automatically included
//!     process_payment(order_id);
//! }
//!
//! #[instrument]
//! fn process_payment(order_id: u64) {
//!     warn!(order_id, "Payment gateway slow");
//! }
//! ```
//!
//! # Integration with Other Layers
//!
//! Combine with other tracing layers for comprehensive observability:
//!
//! ```no_run
//! # #[cfg(logs_enabled)] {
//! use tracing_subscriber::prelude::*;
//! use tracing_subscriber::{fmt, EnvFilter};
//! use tracing_better_stack::BetterStackLayer;
//!
//! let (better_stack_layer, _guard) = BetterStackLayer::builder()
//!     .enable_logs("host", "token")
//!     .build();
//!     
//! tracing_subscriber::registry()
//!     // Better Stack for production logging
//!     .with(better_stack_layer)
//!     // Console output for local development
//!     .with(fmt::layer().pretty())
//!     // Environment-based filtering
//!     .with(EnvFilter::from_default_env())
//!     .init();
//! # }
//! ```
//!
//! # The Worker Guard Pattern
//!
//! This crate follows the same pattern as `tracing-appender::non_blocking`, returning
//! a tuple of `(Layer, WorkerGuard)` from the builder. The guard serves two purposes:
//!
//! 1. **Lifetime Management**: Keeps background worker tasks alive while the guard exists
//! 2. **Graceful Shutdown**: Ensures all buffered logs are flushed before program exit
//!
//! **Important**: The guard variable must be named (not `_`) to prevent immediate drop:
//!
//! ```rust
//! # #[cfg(logs_enabled)] {
//! use tracing_better_stack::BetterStackLayer;
//!
//! // ✅ Correct: Guard kept alive
//! let (layer, guard) = BetterStackLayer::builder()
//!     .enable_logs("host", "token")
//!     .build();
//!
//! // ❌ Wrong: Guard immediately dropped, logs may be lost
//! let (layer, _) = BetterStackLayer::builder()
//!     .enable_logs("host", "token")
//!     .build();
//! # }
//! ```
//!
//! The guard will attempt to flush on drop, but explicit shutdown is recommended for
//! async runtimes to ensure proper cleanup.
//!
//! # How It Works
//!
//! 1. **Event Collection**: The layer intercepts tracing events and converts them to log events
//! 2. **Batching**: Events are collected into batches (configurable size and timeout)
//! 3. **Serialization**: Batches are serialized to MessagePack or JSON
//! 4. **Async Sending**: Batches are sent asynchronously to Better Stack's HTTP API
//! 5. **Retry Logic**: Failed requests are retried with exponential backoff
//! 6. **Graceful Degradation**: Errors are logged but never panic or block your application
//!
//! # Performance Considerations
//!
//! - **Batching**: Reduces network overhead by sending multiple logs in a single request
//! - **Async Processing**: All network I/O happens in background tasks
//! - **MessagePack**: ~30-50% more compact than JSON, reducing bandwidth usage
//! - **Bounded Buffers**: Memory usage is controlled via batch size limits
//! - **Fail-Open**: If Better Stack is unreachable, logs are dropped without affecting your app
//!
//! # OpenTelemetry Tracing Support (Beta)
//!
//! Better Stack now supports distributed tracing via OpenTelemetry Protocol (OTLP).
//! This crate provides optional OTLP trace export alongside traditional log export.
//!
//! ## Enabling OTLP Support
//!
//! Add the `otlp` feature to your dependencies:
//!
//! ```toml
//! [dependencies]
//! tracing-better-stack = { version = "0.1", features = ["otlp"] }
//! ```
//!
//! ## Using OTLP Tracing
//!
//! ```no_run
//! #[cfg(traces_enabled)]
//! use tracing_better_stack::BetterStackLayer;
//! use tracing_subscriber::prelude::*;
//!
//! #[tokio::main]
//! async fn main() {
//!     #[cfg(all(logs_enabled, traces_enabled))]
//!     {
//!         // Configure with both logs and OTLP tracing enabled
//!         // Note: Better Stack uses separate credentials for logs and traces
//!         let (layer, _guard) = BetterStackLayer::builder()
//!             .enable_logs("s1234567.us-east-9.betterstackdata.com", "your-source-token")
//!             .enable_traces("otlp.betterstackdata.com", "your-collector-secret")
//!             .service_name("my-service")  // Optional service name for traces
//!             .build();
//!
//!         tracing_subscriber::registry()
//!             .with(layer)
//!             .init();
//!
//!         // Your traces are now being sent to Better Stack as both logs AND traces!
//!     }
//! }
//! ```
//!
//! ## Trace Correlation
//!
//! When OTLP is disabled, logs still include `trace_id` and `span_id` fields automatically.
//! This allows Better Stack to correlate logs with traces even when using separate
//! OpenTelemetry exporters.
//!
//! # Error Handling
//!
//! This crate is designed to never panic or interfere with your application:
//!
//! - Network errors are logged to stderr and retried
//! - Serialization errors are logged and the batch is dropped
//! - Full batches trigger an immediate send
//! - The layer continues working even if Better Stack is down

// Compile-time check to ensure only one log serialization format is enabled
#[cfg(all(feature = "logs-json", feature = "logs-messagepack"))]
compile_error!(
    "Features 'logs-json' and 'logs-messagepack' are mutually exclusive. \
     Please enable only one log serialization format."
);

// Compile-time check to ensure at least one feature is enabled
#[cfg(not(any(
    feature = "logs-json",
    feature = "logs-messagepack",
    feature = "traces"
)))]
compile_error!(
    "At least one feature must be enabled. \
     Choose from: logs-json, logs-messagepack, traces \
     You can combine traces with either log format."
);

mod config;
mod error;
mod layer;
mod logs;
mod traces;

#[doc(inline)]
pub use config::{
    BetterStackConfigBuilder, LogsConfig, NoFeatures, TracesConfig, WithBoth, WithLogs, WithTraces,
};
#[doc(inline)]
pub use error::{BetterStackError, Result};
#[doc(inline)]
pub use layer::{BetterStackLayer, WorkerGuard};

#[cfg(test)]
mod tests {
    #[cfg(logs_enabled)]
    use super::*;
    #[cfg(logs_enabled)]
    use tracing::{debug, error, info, warn};
    #[cfg(logs_enabled)]
    use tracing_subscriber::prelude::*;

    #[test]
    #[cfg(logs_enabled)]
    fn test_layer_creation() {
        let (_layer, _guard) = BetterStackLayer::builder()
            .enable_logs("s1234567.us-east-9.betterstackdata.com", "test-token")
            .batch_size(50)
            .build();

        // Test that we can create a layer from the builder
        // Following the tracing-appender pattern of returning (Layer, Guard)
    }

    #[tokio::test]
    #[cfg(logs_enabled)]
    async fn test_basic_logging() {
        let (layer, guard) = BetterStackLayer::builder()
            .enable_logs("localhost:3000", "test-token")
            .build();

        let subscriber = tracing_subscriber::registry().with(layer);

        tracing::subscriber::with_default(subscriber, || {
            info!("Test info message");
            warn!("Test warning");
            error!("Test error");
            debug!("Test debug");
        });

        // Properly shutdown to flush
        guard.shutdown().await;
    }
}
