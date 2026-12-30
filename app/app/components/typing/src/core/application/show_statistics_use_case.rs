//! Gives the statistics of a period.

use std::sync::Arc;

use super::journal_error::JournalError;
use super::journal_repository::JournalRepository;
use super::today_service::TodayService;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::progress_value_object::ProgressValueObject;
use crate::core::domain::statistics::spot_statistics_entity::SpotStatisticsEntity;
use crate::core::domain::statistics::statistics_entity::StatisticsEntity;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::core::domain::statistics::statistics_value_object::StatisticsValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::vocabulary_value_object::VocabularyValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// Counts the journal anew for each question about a period that ends today.
#[derive(Debug)]
pub(crate) struct ShowStatisticsUseCase {
    vocabulary: VocabularyValueObject,
    journal: Arc<dyn JournalRepository>,
    today: Arc<dyn TodayService>,
}

impl ShowStatisticsUseCase {
    /// The combinations and words that count are those of the list.
    pub(crate) fn new(
        list: &WordListValueObject,
        journal: Arc<dyn JournalRepository>,
        today: Arc<dyn TodayService>,
    ) -> Self {
        Self {
            vocabulary: VocabularyValueObject::from_list(list),
            journal,
            today,
        }
    }

    /// The statistics of all typing of the period; each table with all its rows or only so many of
    /// the first ones.
    pub(crate) fn execute(
        &self,
        period: PeriodEnum,
        of: StatisticsKindEnum,
        rows: Option<usize>,
    ) -> Result<StatisticsValueObject, JournalError> {
        let mut counted = StatisticsEntity::new(self.question(period, of), &self.vocabulary);
        self.journal.read(&mut |record| counted.apply(record))?;
        let statistics = counted.statistics();
        Ok(match rows {
            Some(rows) => statistics.first(rows),
            None => statistics,
        })
    }

    /// The progress of one letter, combination or word; empty when it was not typed.
    pub(crate) fn execute_for_spot(
        &self,
        period: PeriodEnum,
        of: StatisticsKindEnum,
        spot: &SpotKeyValueObject,
    ) -> Result<ProgressValueObject, JournalError> {
        let question = self.question(period, of);
        let mut counted = SpotStatisticsEntity::new(question, spot, &self.vocabulary);
        self.journal.read(&mut |record| counted.apply(record))?;
        Ok(counted.progress())
    }

    fn question(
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
#[path = "show_statistics_use_case_test.rs"]
mod show_statistics_use_case_test;
