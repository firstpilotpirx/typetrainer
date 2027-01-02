//! The time.

use jiff::Timestamp;

/// Tells the time.
#[cfg_attr(test, mockall::automock)]
pub(crate) trait ClockService: Send + Sync {
    fn now(&self) -> Timestamp;
}
