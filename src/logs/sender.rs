use reqwest::Client;

use super::log_event::LogEvent;
use crate::config::LogsConfig;
use crate::error::Result;

/// Sends a batch of log events to Better Stack with automatic retry logic.
///
/// Implements exponential backoff retry strategy for transient failures.
/// Will retry up to `config.max_retries` times before giving up.
///
/// # Arguments
///
/// * `batch` - Vector of log events to send
/// * `logs_config` - Better Stack logs configuration including endpoint and retry settings
///
/// # Returns
///
/// * `Ok(())` if the batch was successfully sent
/// * `Err(BetterStackError)` if all retry attempts failed
///
/// # Retry Behavior
///
/// Uses exponential backoff starting from `config.initial_retry_delay`,
/// doubling after each failure up to `config.max_retry_delay`.
pub(crate) async fn send_batch(
    batch: Vec<LogEvent>,
    logs_config: &LogsConfig,
    http_client: &Client,
) -> Result<()> {
    let mut retries = 0;
    let mut delay = logs_config.initial_retry_delay;

    loop {
        match send_request(&batch, logs_config, http_client).await {
            Ok(_) => return Ok(()),
            Err(e) => {
                if retries >= logs_config.max_retries {
                    return Err(e);
                }

                eprintln!(
                    "Failed to send logs to Better Stack (attempt {}/{}): {}. Retrying in {:?}",
                    retries + 1,
                    logs_config.max_retries,
                    e,
                    delay
                );

                tokio::time::sleep(delay).await;

                // Exponential backoff with max delay
                delay = std::cmp::min(delay * 2, logs_config.max_retry_delay);
                retries += 1;
            }
        }
    }
}

/// Performs a single HTTP POST request to send logs to Better Stack.
///
/// Sends the batch to the Better Stack ingestion endpoint
/// using bearer token authentication. The format (JSON or MessagePack)
/// is determined by the enabled feature flag.
///
/// # Arguments
///
/// * `batch` - Slice of log events to send
/// * `logs_config` - Better Stack logs configuration with endpoint and authentication
///
/// # Returns
///
/// * `Ok(())` if the request was successful (2xx status)
/// * `Err(BetterStackError)` if the request failed or returned non-2xx status
///
/// # Errors
///
/// Returns an error if:
/// - The HTTP request fails (network issues, timeout, etc.)
/// - Better Stack returns a non-success status code
/// - The response body cannot be read (for error reporting)
async fn send_request(
    batch: &[LogEvent],
    logs_config: &LogsConfig,
    http_client: &Client,
) -> Result<()> {
    // Serialize the batch and set content type based on the feature flag
    // Note: logs-json takes precedence if both are somehow enabled
    #[cfg(all(feature = "logs-json", not(feature = "logs-messagepack")))]
    let (body, content_type) = {
        let body = serde_json::to_vec(&batch)?;
        (body, "application/json")
    };

    #[cfg(feature = "logs-messagepack")]
    let (body, content_type) = {
        let body = rmp_serde::to_vec_named(&batch)?;
        (body, "application/msgpack")
    };

    let response = http_client
        .post(&logs_config.ingestion_url)
        .bearer_auth(&logs_config.source_token)
        .header("Content-Type", content_type)
        .body(body)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(crate::error::BetterStackError::RuntimeError(format!(
            "Better Stack API error: {} - {}",
            status, body
        )));
    }

    Ok(())
}
