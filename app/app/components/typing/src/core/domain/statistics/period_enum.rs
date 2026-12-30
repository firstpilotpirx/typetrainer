//! The time the statistics cover.

use jiff::civil::Date;
use jiff::{Span, ToSpan as _};

use super::slot_enum::SlotEnum;

const DAYS_OF_A_WEEK: i64 = 7;
const DAYS_OF_A_MONTH: i64 = 30;
const MONTHS_OF_A_YEAR: i64 = 12;

/// Today, the last 7 days, the last 30 days, this month and the 11 before it, or everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PeriodEnum {
    Day,
    Week,
    Month,
    Year,
    All,
}

impl PeriodEnum {
    /// The first day of the period that ends today; all time has none.
    pub(crate) fn first_day(self, today: Date) -> Option<Date> {
        let before_today = |days: i64| today.saturating_sub((days - 1).days());
        match self {
            Self::Day => Some(today),
            Self::Week => Some(before_today(DAYS_OF_A_WEEK)),
            Self::Month => Some(before_today(DAYS_OF_A_MONTH)),
            Self::Year => {
                let month = today.first_of_month();
                Some(month.saturating_sub((MONTHS_OF_A_YEAR - 1).months()))
            }
            Self::All => None,
        }
    }

    /// The first day of the period of the same length right before; all time has none.
    pub(crate) fn first_day_before(self, today: Date) -> Option<Date> {
        let first = self.first_day(today)?;
        Some(first.saturating_sub(self.length()?))
    }

    fn length(self) -> Option<Span> {
        match self {
            Self::Day => Some(1.day()),
            Self::Week => Some(DAYS_OF_A_WEEK.days()),
            Self::Month => Some(DAYS_OF_A_MONTH.days()),
            Self::Year => Some(MONTHS_OF_A_YEAR.months()),
            Self::All => None,
        }
    }

    /// What one point of the progress covers, for tests between these days.
    pub(crate) fn slot(self, first: Date, last: Date) -> SlotEnum {
        match self {
            Self::Day => SlotEnum::Test,
            Self::Week => SlotEnum::Day,
            Self::Month => SlotEnum::TwoDays,
            Self::Year => SlotEnum::Month,
            Self::All => SlotEnum::shortest_for(first, last),
        }
    }
}

#[cfg(test)]
#[path = "period_enum_test.rs"]
mod period_enum_test;
