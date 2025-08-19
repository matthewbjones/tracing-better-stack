//! Log ingestion functionality for Better Stack.
//!
//! This module handles sending structured logs to Better Stack's HTTP API,
//! including batching, serialization, and retry logic.

#[cfg(logs_enabled)]
pub(crate) mod batch;
#[cfg(logs_enabled)]
pub(crate) mod log_event;
#[cfg(logs_enabled)]
pub(crate) mod sender;

#[cfg(logs_enabled)]
pub(crate) use batch::BatchProcessor;
#[cfg(logs_enabled)]
pub(crate) use log_event::{LogEvent, LogValue};
