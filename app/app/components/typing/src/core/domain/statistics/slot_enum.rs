//! What one point of the progress covers.

use jiff::civil::Date;
use jiff::{Span, ToSpan as _};

const HOURS_OF_TWO_DAYS: i64 = 48;
const MONTHS_OF_A_QUARTER: i64 = 3;
/// The most points between the first and the last test of all time.
const MOST_POINTS: i64 = 15;
/// The slots all time can have, the shortest first.
const OF_ALL_TIME: [SlotEnum; 4] = [
    SlotEnum::Day,
    SlotEnum::Week,
    SlotEnum::Month,
    SlotEnum::Quarter,
];

/// One test, or some days that follow each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SlotEnum {
    Test,
    Day,
    TwoDays,
    Week,
    Month,
    Quarter,
    Year,
}

impl SlotEnum {
    /// The shortest slot with few enough points between two days; a year when all have more.
    pub(crate) fn shortest_for(first: Date, last: Date) -> Self {
        let fits = |slot: &Self| {
            let from = slot.start(first, first);
            from.saturating_add(slot.length(MOST_POINTS)) > last
        };
        OF_ALL_TIME.into_iter().find(fits).unwrap_or(Self::Year)
    }

    /// The first day of the slot that holds a day. Slots of two days are counted from `origin`.
    pub(crate) fn start(self, day: Date, origin: Date) -> Date {
        match self {
            Self::Test | Self::Day => day,
            Self::TwoDays => {
                let slots = day.duration_since(origin).as_hours() / HOURS_OF_TWO_DAYS;
                origin.saturating_add(self.length(slots))
            }
            Self::Week => {
                let since_monday = day.weekday().to_monday_zero_offset();
                day.saturating_sub(i64::from(since_monday).days())
            }
            Self::Month => day.first_of_month(),
            Self::Quarter => {
                let month = day.first_of_month();
                let since_quarter = (i64::from(month.month()) - 1) % MONTHS_OF_A_QUARTER;
                month.saturating_sub(since_quarter.months())
            }
            Self::Year => day.first_of_year(),
        }
    }

    /// The time so many slots cover.
    fn length(self, slots: i64) -> Span {
        match self {
            Self::Test | Self::Day => slots.days(),
            Self::TwoDays => (2 * slots).days(),
            Self::Week => slots.weeks(),
            Self::Month => slots.months(),
            Self::Quarter => (MONTHS_OF_A_QUARTER * slots).months(),
            Self::Year => slots.years(),
        }
    }
}

#[cfg(test)]
#[path = "slot_enum_test.rs"]
mod slot_enum_test;
