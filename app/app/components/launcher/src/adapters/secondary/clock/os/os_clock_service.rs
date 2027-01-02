//! The clock of the operating system.

use jiff::Timestamp;

use crate::core::application::clock_service::ClockService;

/// Asks the clock of the computer.
#[derive(Debug)]
pub(crate) struct OsClockService;

impl ClockService for OsClockService {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }
}

#[cfg(test)]
#[path = "os_clock_service_test.rs"]
mod os_clock_service_test;
