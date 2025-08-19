# tracing-better-stack

[![Crates.io](https://img.shields.io/crates/v/tracing-better-stack.svg)](https://crates.io/crates/tracing-better-stack)
[![Documentation](https://docs.rs/tracing-better-stack/badge.svg)](https://docs.rs/tracing-better-stack)
[![License](https://img.shields.io/crates/l/tracing-better-stack.svg)](https://github.com/matthewbjones/tracing-better-stack)

A [`tracing-subscriber`](https://github.com/tokio-rs/tracing) layer for sending logs and traces to [Better Stack](https://betterstack.com).

## Features

- 🎯 **Structured Logging**: Full support for tracing's spans and structured fields
- 📊 **Traces Support**: Optional distributed tracing (Beta)
- 🚀 **Async & Non-blocking**: Background tasks handle all network I/O
- 📦 **Automatic Batching**: Efficiently batches logs to minimize HTTP overhead
- 🔄 **Retry Logic**: Exponential backoff for transient failures
- 🗜️ **Multiple Formats**: JSON or MessagePack serialization for logs
- 🛡️ **Graceful Shutdown**: Ensures logs are flushed on exit

## Installation

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = "0.3"
tokio = { version = "1", features = ["rt", "macros"] }

# For Logs feature with JSON format:
tracing-better-stack = { version = "0.1", features = ["logs-json"] }

# For Logs feature with MessagePack format (more efficient):
tracing-better-stack = { version = "0.1", features = ["logs-messagepack"] }

# For both Logs and Traces features:
tracing-better-stack = { version = "0.1", features = ["logs-messagepack", "traces"] }
```

## Quick Start

```rust
use tracing::{info, error};
use tracing_better_stack::BetterStackConfig;
use tracing_subscriber::prelude::*;

#[tokio::main]
async fn main() {
    // Create layer with your Better Stack credentials
    let (layer, guard) = BetterStackConfig::builder()
        .enable_logs(
            "s1234567.us-east-9.betterstackdata.com",  // Your ingesting host
            "your-source-token"                        // Your source token
        )
        .build();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(layer)
        .init();

    // Log with structured fields
    info!(user_id = 123, "User logged in");
    error!(code = "DB_ERROR", "Connection failed");

    // Gracefully shutdown to flush remaining logs
    guard.shutdown().await;
}
```

## Configuration

The builder pattern provides extensive configuration options:

```rust
use std::time::Duration;
use tracing_better_stack::BetterStackConfig;

let (layer, guard) = BetterStackConfig::builder()
    .enable_logs("your-host.betterstackdata.com", "your-token")
    .batch_size(200)                                 // Events per batch (default: 100)
    .batch_timeout(Duration::from_secs(10))          // Max batch wait time (default: 5s)
    .max_retries(5)                                  // Retry attempts (default: 3)
    .initial_retry_delay(Duration::from_millis(200)) // Initial backoff (default: 100ms)
    .max_retry_delay(Duration::from_secs(30))        // Max backoff (default: 10s)
    .include_location(true)                          // Include file/line (default: true)
    .include_spans(true)                             // Include span context (default: true)
    .build();
```

## The ShutdownGuard

The `build()` method returns both a layer and a `ShutdownGuard`. The guard ensures that all pending logs are flushed when your application exits:

```rust
let (layer, guard) = BetterStackConfig::builder()
    .enable_logs("host", "token")
    .build();

// Use the layer...

// Before exiting, flush all logs
guard.shutdown().await;
```

**Important**: Always call `shutdown()` before your application exits to ensure no logs are lost.

## Traces Feature (Beta)

Better Stack now supports distributed tracing. Enable it with the `traces` feature:

```toml
tracing-better-stack = { version = "0.1", features = ["logs-messagepack", "traces"] }
```

```rust
let (layer, guard) = BetterStackConfig::builder()
    .enable_logs("logs-host.betterstackdata.com", "logs-token")
    .enable_traces("traces-host.betterstackdata.com", "traces-secret")
    .service_name("my-service")  // Optional, defaults to crate name
    .build();
```

This sends:
- Structured logs to Better Stack
- Distributed traces to Better Stack
- Automatic correlation through `trace_id` and `span_id` fields

## Examples

See the [examples](examples/) directory:
- [`logs.rs`](examples/logs.rs) - Basic log ingestion
- [`traces.rs`](examples/traces.rs) - Distributed tracing (requires `traces` feature)
- [`logs_and_traces.rs`](examples/logs_and_traces.rs) - Combined logs and traces

Run an example:
```bash
BETTER_STACK_INGESTING_HOST=your-host.betterstackdata.com \
BETTER_STACK_SOURCE_TOKEN=your-token \
cargo run --features logs-messagepack --example logs
```

## Performance Notes

- **MessagePack**: ~30-50% more compact than JSON
- **Batching**: Reduces HTTP requests by grouping events
- **Async**: All I/O happens in background tasks
- **Fail-open**: Network failures don't affect your application

## License

This project is licensed under either of:
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.