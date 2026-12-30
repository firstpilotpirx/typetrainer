//! The date of the operating system.

use jiff::ZonedDateTime;
use jiff::civil::Date;

use crate::core::application::today_service::TodayService;

/// Asks the clock and the time zone of the computer.
#[derive(Debug)]
pub(crate) struct OsTodayService;

impl TodayService for OsTodayService {
    fn today(&self) -> Date {
        ZonedDateTime::now().date()
    }
}

#[cfg(test)]
#[path = "os_today_service_test.rs"]
mod os_today_service_test;
