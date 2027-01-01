//! Gives the progress of the weak spots in a period.

use std::sync::Arc;

use super::journal_error::JournalError;
use super::journal_repository::JournalRepository;
use super::today_service::TodayService;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::progress_value_object::ProgressValueObject;
use crate::core::domain::statistics::spot_statistics_entity::SpotStatisticsEntity;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::core::domain::weakprogress::weak_progress_entity::WeakProgressEntity;
use crate::core::domain::weakprogress::weak_progress_value_object::WeakProgressValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::vocabulary_value_object::VocabularyValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// Counts the journal anew for each question about a period that ends today, tests and practice
/// together.
#[derive(Debug)]
pub(crate) struct ShowWeakProgressUseCase {
    vocabulary: VocabularyValueObject,
    journal: Arc<dyn JournalRepository>,
    today: Arc<dyn TodayService>,
}

impl ShowWeakProgressUseCase {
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

    /// The weak letters, combinations and words; each kind with all its rows or only so many of
    /// the first ones.
    pub(crate) fn execute(
        &self,
        period: PeriodEnum,
        rows: Option<usize>,
    ) -> Result<WeakProgressValueObject, JournalError> {
        let mut counted = WeakProgressEntity::new(self.question(period), &self.vocabulary);
        self.journal.read(&mut |record| counted.apply(record))?;
        let progress = counted.progress();
        Ok(match rows {
            Some(rows) => progress.first(rows),
            None => progress,
        })
    }

    /// The progress of one letter, combination or word; empty when it was not typed.
    pub(crate) fn execute_for_spot(
        &self,
        period: PeriodEnum,
        spot: &SpotKeyValueObject,
    ) -> Result<ProgressValueObject, JournalError> {
        let mut counted = SpotStatisticsEntity::new(self.question(period), spot, &self.vocabulary);
        self.journal.read(&mut |record| counted.apply(record))?;
        Ok(counted.progress())
    }

    fn question(&self, period: PeriodEnum) -> StatisticsQuestionValueObject {
        StatisticsQuestionValueObject {
            period,
            of: StatisticsKindEnum::Both,
            today: self.today.today(),
        }
    }
}

#[cfg(test)]
#[path = "show_weak_progress_use_case_test.rs"]
mod show_weak_progress_use_case_test;
