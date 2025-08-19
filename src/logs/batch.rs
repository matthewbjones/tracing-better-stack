use reqwest::Client;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{Interval, interval};

use super::log_event::LogEvent;
use super::sender::send_batch;
use crate::config::LogsConfig;

/// Processes log events in batches for efficient transmission to Better Stack.
///
/// `BatchProcessor` collects incoming log events and sends them to Better Stack
/// either when the batch reaches the configured size or when the timeout interval
/// expires, whichever comes first.
pub(crate) struct BatchProcessor {
    /// Channel receiver for incoming log events from the tracing layer.
    receiver: UnboundedReceiver<LogEvent>,
    /// Configuration for Better Stack logs including API endpoint, batch size, and timeout.
    logs_config: LogsConfig,
    /// Timer that triggers periodic flushes to ensure events don't sit too long.
    interval: Interval,
    /// Buffer holding log events until they're ready to be sent.
    batch: Vec<LogEvent>,
    /// HTTP client for sending logs to Better Stack.
    http_client: Client,
}

impl BatchProcessor {
    /// Creates a new `BatchProcessor` with the specified configuration.
    ///
    /// # Arguments
    ///
    /// * `receiver` - Channel receiver for incoming log events
    /// * `logs_config` - Better Stack logs configuration containing batch size and timeout settings
    ///
    /// # Returns
    ///
    /// A new `BatchProcessor` instance ready to process log events.
    pub(crate) fn new(receiver: UnboundedReceiver<LogEvent>, logs_config: LogsConfig) -> Self {
        let interval = interval(logs_config.batch_timeout);
        let batch_capacity = logs_config.batch_size;
        let http_client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");
        Self {
            receiver,
            logs_config,
            interval,
            batch: Vec::with_capacity(batch_capacity),
            http_client,
        }
    }

    /// Runs the batch processor, continuously receiving and batching log events.
    ///
    /// This method runs an event loop that:
    /// - Receives log events from the channel
    /// - Adds them to the current batch
    /// - Flushes the batch when it reaches the configured size
    /// - Periodically flushes based on the timeout interval
    /// - Flushes any remaining events when the channel is closed
    ///
    /// The processor continues running until the channel is closed.
    pub(crate) async fn run(mut self) {
        loop {
            tokio::select! {
                recv_result = self.receiver.recv() => {
                    match recv_result {
                        Some(event) => {
                            self.batch.push(event);
                            if self.batch.len() >= self.logs_config.batch_size {
                                self.flush().await;
                            }
                        }
                        None => {
                            // Channel closed, flush any remaining events
                            if !self.batch.is_empty() {
                                self.flush().await;
                            }
                            break;
                        }
                    }
                }
                _ = self.interval.tick() => {
                    if !self.batch.is_empty() {
                        self.flush().await;
                    }
                }
            }
        }
    }

    /// Flushes the current batch of log events to Better Stack.
    ///
    /// This method:
    /// - Checks if the batch is empty and returns early if so
    /// - Replaces the current batch with a new empty batch
    /// - Sends the collected events to Better Stack
    /// - Logs an error if the send operation fails
    async fn flush(&mut self) {
        if self.batch.is_empty() {
            return;
        }

        let batch = std::mem::replace(
            &mut self.batch,
            Vec::with_capacity(self.logs_config.batch_size),
        );

        if let Err(e) = send_batch(batch, &self.logs_config, &self.http_client).await {
            eprintln!("Failed to send batch to Better Stack: {}", e);
        }
    }
}
