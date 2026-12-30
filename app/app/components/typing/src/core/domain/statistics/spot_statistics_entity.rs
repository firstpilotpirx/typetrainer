//! Counts the progress of one spot while the journal is read.

use super::chosen_tests_entity::ChosenTestsEntity;
use super::figures_value_object::FiguresValueObject;
use super::period_sums_value_object::PeriodSumsValueObject;
use super::progress_value_object::ProgressValueObject;
use super::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::vocabulary_value_object::VocabularyValueObject;

/// The samples of a spot in the finished tests so far. It is shown every fact of the journal, the
/// oldest first.
#[derive(Debug)]
pub(crate) struct SpotStatisticsEntity<'a> {
    vocabulary: &'a VocabularyValueObject,
    spot: SpotKeyValueObject,
    tests: ChosenTestsEntity,
    samples: PeriodSumsValueObject<SamplesValueObject>,
}

impl<'a> SpotStatisticsEntity<'a> {
    /// A spot is found in capital letters too.
    pub(crate) fn new(
        question: StatisticsQuestionValueObject,
        spot: &SpotKeyValueObject,
        vocabulary: &'a VocabularyValueObject,
    ) -> Self {
        Self {
            vocabulary,
            spot: SpotKeyValueObject::new(spot.kind, spot.name.to_lowercase()),
            tests: ChosenTestsEntity::new(question),
            samples: PeriodSumsValueObject::default(),
        }
    }

    /// Takes in the next fact; a test without the spot counts nothing.
    pub(crate) fn apply(&mut self, record: JournalRecordEnum) {
        let Some(test) = self.tests.apply(record) else {
            return;
        };
        let start = test.typed.start();
        if let Some(&samples) = test.spots(self.vocabulary).get(&self.spot) {
            self.samples.add(test.part, &start.started_at, samples);
        }
    }

    pub(crate) fn progress(self) -> ProgressValueObject {
        self.samples
            .progress(self.tests.question(), FiguresValueObject::of_spot)
    }
}

#[cfg(test)]
#[path = "spot_statistics_entity_test.rs"]
mod spot_statistics_entity_test;
