//! What the user wants to know.

use jiff::civil::Date;

use super::period_enum::PeriodEnum;
use super::period_part_enum::PeriodPartEnum;
use super::statistics_kind_enum::StatisticsKindEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;

/// A period that ends today, and tests or practice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StatisticsQuestionValueObject {
    pub(crate) period: PeriodEnum,
    pub(crate) of: StatisticsKindEnum,
    /// The day on the calendar of the computer.
    pub(crate) today: Date,
}

impl StatisticsQuestionValueObject {
    /// Every test and every practice there is.
    pub(crate) const EVERYTHING: Self = Self {
        period: PeriodEnum::All,
        of: StatisticsKindEnum::Both,
        today: Date::MAX,
    };

    /// Where a test counts, by the day its first letter had; most count nowhere.
    pub(crate) fn part(self, start: &TestStartValueObject) -> Option<PeriodPartEnum> {
        let day = start.started_at.day();
        let Some(first) = self.first_day() else {
            return self.of.holds(start).then_some(PeriodPartEnum::Now);
        };
        let before = self.period.first_day_before(self.today)?;
        let counted = self.of.holds(start) && (before..=self.today).contains(&day);
        counted.then_some(if day < first {
            PeriodPartEnum::Before
        } else {
            PeriodPartEnum::Now
        })
    }

    /// The first day of the period; all time has none.
    pub(crate) fn first_day(self) -> Option<Date> {
        self.period.first_day(self.today)
    }
}

#[cfg(test)]
#[path = "statistics_question_value_object_test.rs"]
mod statistics_question_value_object_test;
