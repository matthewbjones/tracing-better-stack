/// Test utilities for simulating work and delays.
/// These macros make the intent clearer than raw sleep calls.
///
/// Simulates busy work by sleeping for the specified duration.
/// This makes the intent clearer than raw sleep calls in tests.
#[macro_export]
macro_rules! simulate_busy_work {
    ($millis:expr) => {
        tokio::time::sleep(std::time::Duration::from_millis($millis)).await
    };
}

/// Waits for async operations to complete (e.g., OTLP export, flush).
/// Uses a 2-second delay to ensure all exports complete successfully.
#[macro_export]
macro_rules! wait_for_export {
    () => {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await
    };
}

/// Simulates a brief pause between operations.
/// Uses a 10ms delay for brief pauses in tests.
#[macro_export]
macro_rules! brief_pause {
    () => {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await
    };
}
