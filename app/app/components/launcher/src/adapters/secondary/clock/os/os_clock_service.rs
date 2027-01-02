//! The clock of the operating system.

use std::time::Duration;

use async_trait::async_trait;
use jiff::Timestamp;

use crate::core::application::clock_service::ClockService;

/// Asks the clock of the computer.
#[derive(Debug)]
pub(crate) struct OsClockService;

#[async_trait]
impl ClockService for OsClockService {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }

    async fn pause(&self, length: Duration) {
        tokio::time::sleep(length).await;
    }
}

#[cfg(test)]
#[path = "os_clock_service_test.rs"]
mod os_clock_service_test;
