//! A calendar that stands still.

use jiff::civil::{Date, date};
use typing::TodayService;

/// Always gives the same day.
#[derive(Debug)]
pub(crate) struct FakeTodayService(pub(crate) Date);

impl Default for FakeTodayService {
    /// Tuesday, 30 June 2026.
    fn default() -> Self {
        Self(date(2026, 6, 30))
    }
}

impl TodayService for FakeTodayService {
    fn today(&self) -> Date {
        self.0
    }
}
