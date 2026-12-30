//! The day on the calendar.

use jiff::civil::Date;

/// Tells which day it is for the user.
pub trait TodayService: Send + Sync + std::fmt::Debug {
    /// The date in the time zone of the computer.
    fn today(&self) -> Date;
}
