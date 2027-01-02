//! The time.

use std::time::Duration;

use async_trait::async_trait;
use jiff::Timestamp;

/// Tells the time and lets it pass.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ClockService: Send + Sync + std::fmt::Debug {
    /// This moment.
    fn now(&self) -> Timestamp;

    /// Waits this long.
    async fn pause(&self, length: Duration);
}
