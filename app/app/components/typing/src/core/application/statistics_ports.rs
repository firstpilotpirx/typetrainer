//! What every question about a period needs from outside.

use std::sync::Arc;

use super::journal_repository::JournalRepository;
use super::today_service::TodayService;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;

/// The journal the answers are counted from and the day their period ends on.
#[derive(Debug, Clone)]
pub(crate) struct StatisticsPorts {
    pub(crate) journal: Arc<dyn JournalRepository>,
    pub(crate) today: Arc<dyn TodayService>,
}

impl StatisticsPorts {
    /// The question about a period that ends today.
    pub(crate) fn question(
        &self,
        period: PeriodEnum,
        of: StatisticsKindEnum,
    ) -> StatisticsQuestionValueObject {
        StatisticsQuestionValueObject {
            period,
            of,
            today: self.today.today(),
        }
    }
}

#[cfg(test)]
#[path = "statistics_ports_test.rs"]
mod statistics_ports_test;
