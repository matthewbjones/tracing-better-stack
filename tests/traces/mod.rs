// OpenTelemetry trace export tests

#[cfg(traces_enabled)]
mod base_tests;

#[cfg(traces_enabled)]
mod config_tests;

#[cfg(traces_enabled)]
mod span_tests;
