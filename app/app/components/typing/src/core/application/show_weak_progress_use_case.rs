//! Gives the progress of the weak spots in a period.

use super::journal_error::JournalError;
use super::statistics_ports::StatisticsPorts;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::core::domain::weakprogress::weak_progress_entity::WeakProgressEntity;
use crate::core::domain::weakprogress::weak_progress_value_object::WeakProgressValueObject;
use crate::core::domain::weakspot::vocabulary_value_object::VocabularyValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// Counts the journal anew for each question about a period that ends today, tests and practice
/// together.
#[derive(Debug)]
pub(crate) struct ShowWeakProgressUseCase {
    vocabulary: VocabularyValueObject,
    ports: StatisticsPorts,
}

impl ShowWeakProgressUseCase {
    /// The combinations and words that count are those of the list.
    pub(crate) fn new(list: &WordListValueObject, ports: StatisticsPorts) -> Self {
        Self {
            vocabulary: VocabularyValueObject::from_list(list),
            ports,
        }
    }

    /// The weak letters, combinations and words; each kind with all its rows or only so many of
    /// the first ones.
    pub(crate) fn execute(
        &self,
        period: PeriodEnum,
        rows: Option<usize>,
    ) -> Result<WeakProgressValueObject, JournalError> {
        let question = self.ports.question(period, StatisticsKindEnum::Both);
        let mut counted = WeakProgressEntity::new(question, &self.vocabulary);
        self.ports
            .journal
            .read(&mut |record| counted.apply(record))?;
        let progress = counted.progress();
        Ok(match rows {
            Some(rows) => progress.first(rows),
            None => progress,
        })
    }
}

#[cfg(test)]
#[path = "show_weak_progress_use_case_test.rs"]
mod show_weak_progress_use_case_test;
