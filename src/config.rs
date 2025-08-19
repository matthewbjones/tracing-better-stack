use std::time::Duration;

/// Gets the default service name from the current crate name.
/// Falls back to "unknown-service" if the crate name cannot be determined.
#[cfg(traces_enabled)]
fn default_service_name() -> String {
    std::env::var("CARGO_PKG_NAME").unwrap_or_else(|_| "unknown-service".to_string())
}

/// Configuration for the Better Stack integration.
///
/// This struct is created internally by the builder.
#[derive(Debug, Clone)]
pub(crate) struct BetterStackConfig {
    /// Log ingestion configuration
    #[cfg(logs_enabled)]
    pub logs: Option<LogsConfig>,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    logs: Option<LogsConfig>,

    /// Trace export configuration
    #[cfg(traces_enabled)]
    pub traces: Option<TracesConfig>,
    #[cfg(not(traces_enabled))]
    #[allow(dead_code)]
    traces: Option<TracesConfig>,

    /// Whether to include file and line location in events.
    /// Default: true
    #[cfg(logs_enabled)]
    pub include_location: bool,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    include_location: bool,

    /// Whether to include span context in events.
    /// Default: true
    #[cfg(logs_enabled)]
    pub include_spans: bool,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    include_spans: bool,
}

/// Configuration specific to log ingestion.
#[derive(Debug, Clone)]
pub struct LogsConfig {
    /// The complete ingestion URL for Better Stack.
    #[cfg(logs_enabled)]
    pub(crate) ingestion_url: String,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    ingestion_url: String,

    /// The source token for authentication with Better Stack.
    #[cfg(logs_enabled)]
    pub(crate) source_token: String,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    source_token: String,

    /// Maximum number of events to batch before sending.
    /// Default: 100
    #[cfg(logs_enabled)]
    pub(crate) batch_size: usize,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    batch_size: usize,

    /// Maximum time to wait before sending a batch.
    /// Default: 5 seconds
    #[cfg(logs_enabled)]
    pub(crate) batch_timeout: Duration,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    batch_timeout: Duration,

    /// Maximum number of retry attempts for failed requests.
    /// Default: 3
    #[cfg(logs_enabled)]
    pub(crate) max_retries: usize,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    max_retries: usize,

    /// Initial delay before the first retry attempt.
    /// Default: 100ms
    #[cfg(logs_enabled)]
    pub(crate) initial_retry_delay: Duration,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    initial_retry_delay: Duration,

    /// Maximum delay between retry attempts.
    /// Default: 10 seconds
    #[cfg(logs_enabled)]
    pub(crate) max_retry_delay: Duration,
    #[cfg(not(logs_enabled))]
    #[allow(dead_code)]
    max_retry_delay: Duration,
}

/// Configuration specific to trace export.
#[derive(Debug, Clone)]
pub struct TracesConfig {
    /// The complete OTLP collector endpoint URL.
    #[cfg(traces_enabled)]
    pub(crate) collector_endpoint: String,
    #[cfg(not(traces_enabled))]
    #[allow(dead_code)]
    collector_endpoint: String,

    /// The Better Stack OTLP collector secret for authentication.
    #[cfg(traces_enabled)]
    pub(crate) collector_secret: String,
    #[cfg(not(traces_enabled))]
    #[allow(dead_code)]
    collector_secret: String,

    /// The service name to use in OpenTelemetry traces.
    /// Defaults to the current crate name if not specified.
    #[cfg(traces_enabled)]
    pub(crate) service_name: String,
    #[cfg(not(traces_enabled))]
    #[allow(dead_code)]
    service_name: String,
}

// Typestate markers
pub struct NoFeatures;
pub struct WithLogs;
pub struct WithTraces;
pub struct WithBoth;

/// Builder for creating a `BetterStackConfig`.
///
/// Uses typestate pattern to provide different methods based on enabled features.
pub struct BetterStackConfigBuilder<State> {
    logs: Option<LogsConfig>,
    traces: Option<TracesConfig>,
    include_location: bool,
    include_spans: bool,
    _state: std::marker::PhantomData<State>,
}

impl BetterStackConfigBuilder<NoFeatures> {
    /// Creates a new configuration builder.
    pub(crate) fn new() -> Self {
        Self {
            logs: None,
            traces: None,
            include_location: true,
            include_spans: true,
            _state: std::marker::PhantomData,
        }
    }

    /// Enable log ingestion with Better Stack.
    ///
    /// # Arguments
    ///
    /// * `ingesting_host` - The Better Stack ingesting host for your source
    /// * `source_token` - Your Better Stack source token for authentication
    #[cfg(logs_enabled)]
    pub fn enable_logs(
        mut self,
        ingesting_host: impl Into<String>,
        source_token: impl Into<String>,
    ) -> BetterStackConfigBuilder<WithLogs> {
        let host = ingesting_host.into();
        debug_assert!(!host.starts_with("http"), "Use hostname only, not URL");

        self.logs = Some(LogsConfig {
            ingestion_url: format!("https://{}", host),
            source_token: source_token.into(),
            batch_size: 100,
            batch_timeout: Duration::from_secs(5),
            max_retries: 3,
            initial_retry_delay: Duration::from_millis(100),
            max_retry_delay: Duration::from_secs(10),
        });

        BetterStackConfigBuilder {
            logs: self.logs,
            traces: self.traces,
            include_location: self.include_location,
            include_spans: self.include_spans,
            _state: std::marker::PhantomData,
        }
    }

    /// Enable trace export with Better Stack OTLP.
    ///
    /// # Arguments
    ///
    /// * `collector_sink_host` - The Better Stack OTLP collector host
    /// * `collector_secret` - Your Better Stack OTLP collector secret
    #[cfg(traces_enabled)]
    pub fn enable_traces(
        mut self,
        collector_sink_host: impl Into<String>,
        collector_secret: impl Into<String>,
    ) -> BetterStackConfigBuilder<WithTraces> {
        let host = collector_sink_host.into();
        debug_assert!(!host.starts_with("http"), "Use hostname only, not URL");

        self.traces = Some(TracesConfig {
            collector_endpoint: format!("https://{}/v1/traces", host),
            collector_secret: collector_secret.into(),
            service_name: default_service_name(),
        });

        BetterStackConfigBuilder {
            logs: self.logs,
            traces: self.traces,
            include_location: self.include_location,
            include_spans: self.include_spans,
            _state: std::marker::PhantomData,
        }
    }
}

impl BetterStackConfigBuilder<WithLogs> {
    /// Enable trace export with Better Stack OTLP.
    #[cfg(traces_enabled)]
    pub fn enable_traces(
        mut self,
        collector_sink_host: impl Into<String>,
        collector_secret: impl Into<String>,
    ) -> BetterStackConfigBuilder<WithBoth> {
        let host = collector_sink_host.into();
        debug_assert!(!host.starts_with("http"), "Use hostname only, not URL");

        self.traces = Some(TracesConfig {
            collector_endpoint: format!("https://{}/v1/traces", host),
            collector_secret: collector_secret.into(),
            service_name: default_service_name(),
        });

        BetterStackConfigBuilder {
            logs: self.logs,
            traces: self.traces,
            include_location: self.include_location,
            include_spans: self.include_spans,
            _state: std::marker::PhantomData,
        }
    }

    /// Set the maximum number of events to batch before sending.
    pub fn batch_size(mut self, size: usize) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.batch_size = size;
        }
        self
    }

    /// Set the maximum time to wait before sending a batch.
    pub fn batch_timeout(mut self, timeout: Duration) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.batch_timeout = timeout;
        }
        self
    }

    /// Set the maximum number of retry attempts for failed requests.
    pub fn max_retries(mut self, retries: usize) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.max_retries = retries;
        }
        self
    }

    /// Set the initial delay before the first retry attempt.
    pub fn initial_retry_delay(mut self, delay: Duration) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.initial_retry_delay = delay;
        }
        self
    }

    /// Set the maximum delay between retry attempts.
    pub fn max_retry_delay(mut self, delay: Duration) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.max_retry_delay = delay;
        }
        self
    }
}

impl BetterStackConfigBuilder<WithTraces> {
    /// Set the service name for OpenTelemetry traces.
    /// If not called, defaults to the current crate name.
    #[cfg(traces_enabled)]
    pub fn service_name(mut self, name: impl Into<String>) -> Self {
        if let Some(ref mut traces) = self.traces {
            traces.service_name = name.into();
        }
        self
    }

    /// Enable log ingestion with Better Stack.
    #[cfg(logs_enabled)]
    pub fn enable_logs(
        mut self,
        ingesting_host: impl Into<String>,
        source_token: impl Into<String>,
    ) -> BetterStackConfigBuilder<WithBoth> {
        let host = ingesting_host.into();
        debug_assert!(!host.starts_with("http"), "Use hostname only, not URL");

        self.logs = Some(LogsConfig {
            ingestion_url: format!("https://{}", host),
            source_token: source_token.into(),
            batch_size: 100,
            batch_timeout: Duration::from_secs(5),
            max_retries: 3,
            initial_retry_delay: Duration::from_millis(100),
            max_retry_delay: Duration::from_secs(10),
        });

        BetterStackConfigBuilder {
            logs: self.logs,
            traces: self.traces,
            include_location: self.include_location,
            include_spans: self.include_spans,
            _state: std::marker::PhantomData,
        }
    }
}

impl BetterStackConfigBuilder<WithBoth> {
    /// Set the maximum number of events to batch before sending.
    pub fn batch_size(mut self, size: usize) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.batch_size = size;
        }
        self
    }

    /// Set the maximum time to wait before sending a batch.
    pub fn batch_timeout(mut self, timeout: Duration) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.batch_timeout = timeout;
        }
        self
    }

    /// Set the maximum number of retry attempts for failed requests.
    pub fn max_retries(mut self, retries: usize) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.max_retries = retries;
        }
        self
    }

    /// Set the initial delay before the first retry attempt.
    pub fn initial_retry_delay(mut self, delay: Duration) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.initial_retry_delay = delay;
        }
        self
    }

    /// Set the maximum delay between retry attempts.
    pub fn max_retry_delay(mut self, delay: Duration) -> Self {
        if let Some(ref mut logs) = self.logs {
            logs.max_retry_delay = delay;
        }
        self
    }
}

impl BetterStackConfigBuilder<WithBoth> {
    /// Set the service name for OpenTelemetry traces.
    /// If not called, defaults to the current crate name.
    #[cfg(traces_enabled)]
    pub fn service_name(mut self, name: impl Into<String>) -> Self {
        if let Some(ref mut traces) = self.traces {
            traces.service_name = name.into();
        }
        self
    }
}

// Common methods available in all states (except NoFeatures)
macro_rules! impl_common_builder_methods {
    ($($state:ty),+) => {
        $(
            impl BetterStackConfigBuilder<$state> {
                /// Set whether to include file and line location in events.
                pub fn include_location(mut self, include: bool) -> Self {
                    self.include_location = include;
                    self
                }

                /// Set whether to include span context in events.
                pub fn include_spans(mut self, include: bool) -> Self {
                    self.include_spans = include;
                    self
                }

                /// Build the final Better Stack layer with the default Registry subscriber.
                ///
                /// Returns a tuple of (layer, guard). The guard MUST have its
                /// `shutdown()` method called before your program exits to ensure
                /// all data is properly flushed to Better Stack.
                ///
                /// This method uses `tracing_subscriber::Registry` as the subscriber type,
                /// which is the most common choice. If you need a different subscriber type,
                /// use `build_with<S>()` instead.
                ///
                /// # Example
                ///
                /// ```rust,no_run
                /// # #[cfg(logs_enabled)] {
                /// # #[tokio::main]
                /// # async fn main() {
                /// use tracing_better_stack::BetterStackLayer;
                ///
                /// let (layer, guard) = BetterStackLayer::builder()
                ///     .enable_logs("host", "token")
                ///     .build();
                ///
                /// // ... use the layer ...
                ///
                /// // IMPORTANT: Call before exiting!
                /// guard.shutdown().await;
                /// # }
                /// # }
                /// ```
                pub fn build(self) -> (crate::layer::BetterStackLayer<tracing_subscriber::Registry>, crate::layer::WorkerGuard) {
                    self.build_with::<tracing_subscriber::Registry>()
                }

                /// Build the final Better Stack layer with a custom subscriber type.
                ///
                /// Returns a tuple of (layer, guard). The guard MUST have its
                /// `shutdown()` method called before your program exits to ensure
                /// all data is properly flushed to Better Stack.
                ///
                /// Use this method when you need a specific subscriber type other than
                /// the default `Registry`. For most use cases, `build()` is preferred.
                ///
                /// # Example
                ///
                /// ```rust,no_run
                /// # #[cfg(logs_enabled)] {
                /// # #[tokio::main]
                /// # async fn main() {
                /// use tracing_better_stack::BetterStackLayer;
                /// use tracing_subscriber::FmtSubscriber;
                ///
                /// // Using a custom subscriber type
                /// let (layer, guard) = BetterStackLayer::builder()
                ///     .enable_logs("host", "token")
                ///     .build_with::<FmtSubscriber>();
                ///
                /// // ... use the layer ...
                ///
                /// guard.shutdown().await;
                /// # }
                /// # }
                /// ```
                pub fn build_with<S>(self) -> (crate::layer::BetterStackLayer<S>, crate::layer::WorkerGuard)
                where
                    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
                {
                    let config = BetterStackConfig {
                        logs: self.logs,
                        traces: self.traces,
                        include_location: self.include_location,
                        include_spans: self.include_spans,
                    };
                    crate::layer::BetterStackLayer::new(config)
                }
            }
        )+
    };
}

impl_common_builder_methods!(WithLogs, WithTraces, WithBoth);

// Test-only override methods for setting complete URLs
impl<State> BetterStackConfigBuilder<State> {
    /// Override the logs ingestion URL. This is intended for testing only.
    #[doc(hidden)]
    #[cfg(logs_enabled)]
    pub fn with_logs_endpoint(mut self, url: impl Into<String>) -> Self {
        if let Some(logs) = &mut self.logs {
            logs.ingestion_url = url.into();
        }
        self
    }

    /// Override the traces collector endpoint. This is intended for testing only.
    #[doc(hidden)]
    #[cfg(traces_enabled)]
    pub fn with_traces_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        if let Some(traces) = &mut self.traces {
            traces.collector_endpoint = endpoint.into();
        }
        self
    }
}
