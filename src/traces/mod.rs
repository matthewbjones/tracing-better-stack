//! OpenTelemetry trace export functionality for Better Stack.
//!
//! This module handles exporting distributed traces to Better Stack's OTLP endpoint,
//! enabling trace visualization with waterfall charts and span relationships.

#[cfg(traces_enabled)]
pub(crate) mod sender;

#[cfg(traces_enabled)]
pub(crate) use sender::{create_otlp_layer, shutdown_tracer_provider};
