#[cfg(logs_enabled)]
use std::collections::HashMap;
use std::sync::Arc;
#[cfg(any(logs_enabled, traces_enabled))]
use std::sync::Mutex;
#[cfg(logs_enabled)]
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
#[cfg(logs_enabled)]
use tracing::Level;
use tracing::{Event, Subscriber};
use tracing_subscriber::Layer;
#[allow(unused_imports)]
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::LookupSpan;

use crate::config::BetterStackConfig;
#[cfg(logs_enabled)]
use crate::logs::{BatchProcessor, LogEvent, LogValue};

#[cfg(traces_enabled)]
use tracing_opentelemetry::OpenTelemetryLayer;

/// A tracing layer that sends log events to Better Stack.
///
/// `BetterStackLayer` implements the `tracing_subscriber::Layer` trait and can be
/// used with any tracing subscriber to automatically send structured log events
/// to Better Stack's log management platform.
///
/// The layer batches events for efficient transmission and handles retries
/// automatically based on the provided configuration.
///
/// # Example
///
/// ```rust,no_run
/// # #[cfg(logs_enabled)] {
/// use tracing_subscriber::prelude::*;
/// use tracing_better_stack::BetterStackLayer;
///
/// # #[tokio::main]
/// # async fn main() {
/// let (layer, guard) = BetterStackLayer::builder()
///     .enable_logs("s1234567.us-east-9.betterstackdata.com", "source_token")
///     .batch_size(100)
///     .build();
///
/// tracing_subscriber::registry()
///     .with(layer)
///     .init();
///     
/// // Must call before exit:
/// guard.shutdown().await;
/// # }
/// # }
/// ```
pub struct BetterStackLayer<S> {
    /// Shared shutdown state
    #[cfg_attr(not(logs_enabled), allow(dead_code))]
    shutdown_state: SharedShutdownState,
    /// Configuration for Better Stack integration.
    #[cfg_attr(not(logs_enabled), allow(dead_code))]
    config: Arc<BetterStackConfig>,
    /// OpenTelemetry layer for traces (when traces are enabled)
    #[cfg(traces_enabled)]
    otlp_layer: Option<OpenTelemetryLayer<S, opentelemetry_sdk::trace::Tracer>>,
    /// Phantom data for subscriber type
    _phantom: std::marker::PhantomData<S>,
}

impl BetterStackLayer<()> {
    /// Creates a new configuration builder for the Better Stack layer.
    ///
    /// # Example
    ///
    /// ```rust
    /// # #[cfg(logs_enabled)] {
    /// use tracing_better_stack::BetterStackLayer;
    ///
    /// let (layer, guard) = BetterStackLayer::builder()
    ///     .enable_logs("s1234567.us-east-9.betterstackdata.com", "source_token")
    ///     .build();
    /// # }
    /// # #[cfg(traces_enabled)] {
    /// # use tracing_better_stack::BetterStackLayer;
    /// # let (layer, guard) = BetterStackLayer::builder()
    /// #     .enable_traces("otel.logs.betterstack.com", "collector_secret")
    /// #     .build();
    /// # }
    /// ```
    pub fn builder() -> crate::config::BetterStackConfigBuilder<crate::config::NoFeatures> {
        crate::config::BetterStackConfigBuilder::new()
    }
}

impl<S> BetterStackLayer<S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    /// Creates a new Better Stack layer with the specified configuration and worker guard.
    ///
    /// This method is private - use `BetterStackLayer::builder().build()` instead.
    pub(crate) fn new(config: BetterStackConfig) -> (Self, WorkerGuard) {
        // Create shared shutdown state
        let shutdown_state = SharedShutdownState::new();

        // Create OTLP layer if traces are configured
        #[cfg(traces_enabled)]
        let otlp_layer = if let Some(ref traces_config) = config.traces {
            match crate::traces::create_otlp_layer::<S>(traces_config) {
                Ok((layer, provider)) => {
                    // Store the provider in the shared state for this layer instance
                    {
                        let mut guard = shutdown_state.tracer_provider.lock().unwrap();
                        *guard = Some(provider);
                    }
                    eprintln!("OTLP traces initialized successfully");
                    Some(layer)
                }
                Err(e) => {
                    eprintln!("Warning: Failed to initialize OTLP traces: {}", e);
                    None
                }
            }
        } else {
            None
        };

        let layer = Self {
            shutdown_state: shutdown_state.clone(),
            config: Arc::new(config),
            #[cfg(traces_enabled)]
            otlp_layer,
            _phantom: std::marker::PhantomData,
        };

        // Create worker guard with shared state
        let guard = WorkerGuard::new(shutdown_state);

        (layer, guard)
    }

    /// Ensures the background batch processor is initialized.
    ///
    /// This method lazily initializes the batch processor on first use,
    /// spawning it on the current Tokio runtime if available.
    /// Only initializes if logs are configured.
    #[cfg(logs_enabled)]
    fn ensure_initialized(&self) {
        // Only initialize if logs are configured
        if self.config.logs.is_none() {
            return;
        }

        // Don't initialize if we're shutting down
        if self
            .shutdown_state
            .is_shutting_down
            .load(std::sync::atomic::Ordering::Acquire)
        {
            return;
        }

        let mut sender = self.shutdown_state.logs_sender.lock().unwrap();
        if sender.is_none()
            && let Ok(handle) = tokio::runtime::Handle::try_current()
        {
            let (tx, rx) = unbounded_channel();
            let config = Arc::clone(&self.config);

            // Spawn the batch processor and store its handle
            let join_handle = handle.spawn(async move {
                if let Some(logs_config) = config.logs.clone() {
                    let processor = BatchProcessor::new(rx, logs_config);
                    processor.run().await;
                }
            });

            // Store the sender and join handle in shared state
            *sender = Some(tx);
            *self.shutdown_state.logs_handle.lock().unwrap() = Some(join_handle);
        }
    }

    /// Sends a log event to the batch processor.
    ///
    /// This method ensures the processor is initialized and then sends
    /// the event through the channel. If the channel is closed, an error
    /// is logged to stderr. Only sends if logs are configured.
    #[cfg(logs_enabled)]
    fn send_event(&self, event: LogEvent) {
        // Only send events if logs are configured
        if self.config.logs.is_none() {
            return;
        }

        self.ensure_initialized();

        if let Some(tx) = self.shutdown_state.logs_sender.lock().unwrap().as_ref()
            && tx.send(event).is_err()
        {
            eprintln!("Failed to send event to Better Stack: channel closed");
        }
    }
}

impl<S> Layer<S> for BetterStackLayer<S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        // Only process log events if logs are configured
        #[cfg(logs_enabled)]
        if self.config.logs.is_some() {
            let mut fields = HashMap::new();
            let mut visitor = FieldVisitor::new(&mut fields);
            event.record(&mut visitor);

            let level = match *event.metadata().level() {
                Level::ERROR => "error",
                Level::WARN => "warn",
                Level::INFO => "info",
                Level::DEBUG => "debug",
                Level::TRACE => "trace",
            };

            // Extract message from fields if present
            let message = fields
                .remove("message")
                .and_then(|v| match v {
                    LogValue::String(s) => Some(s),
                    _ => None,
                })
                .unwrap_or_default();

            // Create the log event
            let mut log_event =
                LogEvent::new(level, message).with_target(event.metadata().target());

            // Add location information if enabled
            if self.config.include_location {
                let file = event.metadata().file().map(|s| s.to_string());
                let line = event.metadata().line();
                log_event = log_event.with_location(file, line);
            }

            // Add span information and trace context
            if let Some(scope) = ctx.event_scope(event) {
                let mut span_fields = HashMap::new();
                let mut span_name = String::new();
                let mut current_span_id: Option<String> = None;
                let mut trace_id: Option<String> = None;

                // Collect all spans into a vec first to avoid moving scope
                let spans: Vec<_> = scope.from_root().collect();

                for span in &spans {
                    // Use the first (root) span's ID as the trace_id
                    if trace_id.is_none() {
                        trace_id = Some(format!("{:x}", span.id().into_u64()));
                    }

                    if span_name.is_empty() {
                        span_name = span.name().to_string();
                    }

                    let extensions = span.extensions();
                    // Collect span fields
                    if self.config.include_spans
                        && let Some(visitor) = extensions.get::<SpanFieldStorage>()
                    {
                        span_fields.extend(visitor.fields.clone());
                    }
                }

                // Get the current (leaf) span ID
                if let Some(current_span) = spans.last() {
                    current_span_id = Some(format!("{:x}", current_span.id().into_u64()));
                }

                // Add span info if enabled
                if self.config.include_spans && !span_name.is_empty() && !span_fields.is_empty() {
                    log_event = log_event.with_span(span_name, span_fields);
                }

                // Always add trace context when available
                if let Some(tid) = trace_id {
                    log_event = log_event.with_trace_id(tid);
                }
                if let Some(sid) = current_span_id {
                    log_event = log_event.with_span_id(sid);
                }
            }

            // Add remaining fields to the log event
            for (key, value) in fields {
                log_event.add_field(key, value);
            }

            self.send_event(log_event);
        }

        // Delegate to OTLP layer if traces are configured
        #[cfg(traces_enabled)]
        if let Some(ref otlp_layer) = self.otlp_layer {
            otlp_layer.on_event(event, ctx);
        }
    }

    fn on_new_span(
        &self,
        attrs: &tracing::span::Attributes<'_>,
        id: &tracing::span::Id,
        ctx: Context<'_, S>,
    ) {
        // Handle span fields for logs if logs are configured and spans are enabled
        #[cfg(logs_enabled)]
        if self.config.logs.is_some() && self.config.include_spans {
            let span = ctx.span(id).unwrap();
            let mut fields = HashMap::new();
            let mut visitor = FieldVisitor::new(&mut fields);
            attrs.record(&mut visitor);

            let mut extensions = span.extensions_mut();
            extensions.insert(SpanFieldStorage { fields });
        }

        // Delegate to OTLP layer if traces are configured
        #[cfg(traces_enabled)]
        if let Some(ref otlp_layer) = self.otlp_layer {
            otlp_layer.on_new_span(attrs, id, ctx);
        }
    }

    fn on_enter(&self, id: &tracing::span::Id, ctx: Context<'_, S>) {
        #[cfg(not(traces_enabled))]
        let _ = (id, ctx);

        // Delegate to OTLP layer if traces are configured
        #[cfg(traces_enabled)]
        if let Some(ref otlp_layer) = self.otlp_layer {
            otlp_layer.on_enter(id, ctx);
        }
    }

    fn on_exit(&self, id: &tracing::span::Id, ctx: Context<'_, S>) {
        #[cfg(not(traces_enabled))]
        let _ = (id, ctx);

        // Delegate to OTLP layer if traces are configured
        #[cfg(traces_enabled)]
        if let Some(ref otlp_layer) = self.otlp_layer {
            otlp_layer.on_exit(id, ctx);
        }
    }

    fn on_close(&self, id: tracing::span::Id, ctx: Context<'_, S>) {
        #[cfg(not(traces_enabled))]
        let _ = (id, ctx);

        // Delegate to OTLP layer if traces are configured
        #[cfg(traces_enabled)]
        if let Some(ref otlp_layer) = self.otlp_layer {
            otlp_layer.on_close(id, ctx);
        }
    }

    fn on_record(
        &self,
        id: &tracing::span::Id,
        values: &tracing::span::Record<'_>,
        ctx: Context<'_, S>,
    ) {
        // Handle record for logs if configured
        #[cfg(logs_enabled)]
        if self.config.logs.is_some()
            && self.config.include_spans
            && let Some(span) = ctx.span(id)
        {
            let mut fields = HashMap::new();
            let mut visitor = FieldVisitor::new(&mut fields);
            values.record(&mut visitor);

            let mut extensions = span.extensions_mut();
            if let Some(storage) = extensions.get_mut::<SpanFieldStorage>() {
                storage.fields.extend(fields);
            }
        }

        // Delegate to OTLP layer if traces are configured
        #[cfg(traces_enabled)]
        if let Some(ref otlp_layer) = self.otlp_layer {
            otlp_layer.on_record(id, values, ctx);
        }
    }
}

#[cfg(logs_enabled)]
struct SpanFieldStorage {
    fields: HashMap<String, LogValue>,
}

#[cfg(logs_enabled)]
struct FieldVisitor<'a> {
    fields: &'a mut HashMap<String, LogValue>,
}

#[cfg(logs_enabled)]
impl<'a> FieldVisitor<'a> {
    fn new(fields: &'a mut HashMap<String, LogValue>) -> Self {
        Self { fields }
    }
}

#[cfg(logs_enabled)]
impl<'a> tracing::field::Visit for FieldVisitor<'a> {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        self.fields.insert(
            field.name().to_string(),
            LogValue::String(value.to_string()),
        );
    }

    fn record_i64(&mut self, field: &tracing::field::Field, value: i64) {
        self.fields
            .insert(field.name().to_string(), LogValue::Number(value));
    }

    fn record_u64(&mut self, field: &tracing::field::Field, value: u64) {
        self.fields
            .insert(field.name().to_string(), LogValue::Number(value as i64));
    }

    fn record_bool(&mut self, field: &tracing::field::Field, value: bool) {
        self.fields
            .insert(field.name().to_string(), LogValue::Bool(value));
    }

    fn record_f64(&mut self, field: &tracing::field::Field, value: f64) {
        self.fields
            .insert(field.name().to_string(), LogValue::Float(value));
    }

    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.fields.insert(
            field.name().to_string(),
            LogValue::String(format!("{:?}", value)),
        );
    }
}

/// Shared state for coordinating shutdown between the layer and guard.
#[derive(Clone)]
pub(crate) struct SharedShutdownState {
    /// Handle to the logs batch processor task
    #[cfg(logs_enabled)]
    logs_handle: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
    /// Sender for log events (drop to signal shutdown)
    #[cfg(logs_enabled)]
    logs_sender: Arc<Mutex<Option<UnboundedSender<LogEvent>>>>,
    /// Flag to indicate shutdown is in progress
    #[cfg(logs_enabled)]
    is_shutting_down: Arc<std::sync::atomic::AtomicBool>,
    /// The tracer provider for this layer instance
    #[cfg(traces_enabled)]
    tracer_provider: Arc<Mutex<Option<opentelemetry_sdk::trace::SdkTracerProvider>>>,
}

impl SharedShutdownState {
    fn new() -> Self {
        Self {
            #[cfg(logs_enabled)]
            logs_handle: Arc::new(Mutex::new(None)),
            #[cfg(logs_enabled)]
            logs_sender: Arc::new(Mutex::new(None)),
            #[cfg(logs_enabled)]
            is_shutting_down: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            #[cfg(traces_enabled)]
            tracer_provider: Arc::new(Mutex::new(None)),
        }
    }
}

/// A guard that manages background worker tasks and ensures graceful shutdown.
///
/// This guard ensures that logs and traces are properly flushed when your application
/// exits. The guard **MUST** be kept alive for the entire duration of your program,
/// and [`shutdown()`](WorkerGuard::shutdown) **MUST** be called before your program
/// terminates to ensure all data is sent to Better Stack.
///
/// # Important
///
/// Dropping the guard without calling `shutdown()` will result in lost logs and traces.
/// The guard will emit a warning if dropped without proper shutdown, but it will NOT
/// attempt to flush data synchronously in the `Drop` implementation (following the
/// pattern of `tracing_appender::non_blocking::WorkerGuard`).
///
/// **Do not** use `let _ = guard` or otherwise discard the guard. Keep it alive and
/// call `shutdown()` explicitly before your program exits.
///
/// # Example
///
/// ```rust,no_run
/// # #[cfg(logs_enabled)] {
/// # #[tokio::main]
/// # async fn main() {
/// use tracing_better_stack::BetterStackLayer;
/// use tracing_subscriber::prelude::*;
///
/// let (layer, guard) = BetterStackLayer::builder()
///     .enable_logs("host", "token")
///     .build();
///
/// tracing_subscriber::registry()
///     .with(layer)
///     .init();
///
/// // ... your application code ...
///
/// // CRITICAL: Must call shutdown before exiting to flush all logs/traces!
/// guard.shutdown().await;
/// # }
/// # }
/// ```
pub struct WorkerGuard {
    state: SharedShutdownState,
}

impl WorkerGuard {
    /// Creates a new shutdown guard.
    pub(crate) fn new(state: SharedShutdownState) -> Self {
        Self { state }
    }

    /// Shuts down and flushes all pending logs and traces.
    ///
    /// This method **MUST** be called before your program exits to ensure
    /// all data is sent to Better Stack. Failing to call this method will
    /// result in lost logs and traces.
    ///
    /// The shutdown process will:
    /// 1. Close the logs channel, signaling the batch processor to flush
    /// 2. Wait for the batch processor to complete
    /// 3. Shutdown the traces provider and wait for it to flush
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # #[cfg(logs_enabled)] {
    /// # #[tokio::main]
    /// # async fn main() {
    /// # use tracing_better_stack::BetterStackLayer;
    /// let (layer, guard) = BetterStackLayer::builder()
    ///     .enable_logs("host", "token")
    ///     .build();
    ///
    /// // ... use the layer ...
    ///
    /// // Must call before exiting:
    /// guard.shutdown().await;
    /// # }
    /// # }
    /// ```
    pub async fn shutdown(self) {
        // Close logs channel and wait for processor to finish
        #[cfg(logs_enabled)]
        {
            // Set shutdown flag to prevent new initializations
            self.state
                .is_shutting_down
                .store(true, std::sync::atomic::Ordering::Release);

            // Drop the sender to signal shutdown
            if let Some(sender) = self.state.logs_sender.lock().unwrap().take() {
                drop(sender);
            }

            // Wait for the batch processor to complete
            let handle = self.state.logs_handle.lock().unwrap().take();
            if let Some(handle) = handle {
                let _ = handle.await;
            }
        }

        // Shutdown traces
        #[cfg(traces_enabled)]
        {
            let provider = {
                let mut guard = self.state.tracer_provider.lock().unwrap();
                guard.take()
            };

            if let Some(provider) = provider {
                crate::traces::shutdown_tracer_provider(provider);
                // Give time for the provider to complete shutdown
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        }
    }
}

impl Drop for WorkerGuard {
    fn drop(&mut self) {
        // Only warn if shutdown wasn't called - don't attempt to block
        // This follows the pattern of tracing_appender::non_blocking
        #[cfg(logs_enabled)]
        if !self
            .state
            .is_shutting_down
            .load(std::sync::atomic::Ordering::Acquire)
        {
            eprintln!("WARNING: WorkerGuard dropped without calling shutdown().");
            eprintln!(
                "         Some logs and traces may be lost. Call guard.shutdown().await before exiting."
            );
        }
    }
}
