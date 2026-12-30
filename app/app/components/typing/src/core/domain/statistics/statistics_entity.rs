//! Counts the statistics of a period while the journal is read.

use std::collections::HashMap;

use super::chosen_test_value_object::ChosenTestValueObject;
use super::chosen_tests_entity::ChosenTestsEntity;
use super::figures_value_object::FiguresValueObject;
use super::period_part_enum::PeriodPartEnum;
use super::period_sums_value_object::PeriodSumsValueObject;
use super::spot_table_value_object::SpotTableValueObject;
use super::statistics_question_value_object::StatisticsQuestionValueObject;
use super::statistics_value_object::StatisticsValueObject;
use super::weighted_result_value_object::WeightedResultValueObject;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::vocabulary_value_object::VocabularyValueObject;

/// The sums of the finished tests so far. It is shown every fact of the journal, the oldest first.
#[derive(Debug)]
pub(crate) struct StatisticsEntity<'a> {
    vocabulary: &'a VocabularyValueObject,
    tests: ChosenTestsEntity,
    results: PeriodSumsValueObject<WeightedResultValueObject>,
    spots: HashMap<SpotKeyValueObject, SamplesValueObject>,
}

impl<'a> StatisticsEntity<'a> {
    pub(crate) fn new(
        question: StatisticsQuestionValueObject,
        vocabulary: &'a VocabularyValueObject,
    ) -> Self {
        Self {
            vocabulary,
            tests: ChosenTestsEntity::new(question),
            results: PeriodSumsValueObject::default(),
            spots: HashMap::new(),
        }
    }

    /// Takes in the next fact; an unfinished test counts nothing.
    pub(crate) fn apply(&mut self, record: JournalRecordEnum) {
        if let Some(test) = self.tests.apply(record) {
            self.add(&test);
        }
    }

    fn add(&mut self, test: &ChosenTestValueObject) {
        let start = test.typed.start();
        let result = test.typed.result(test.ending);
        let weighted = WeightedResultValueObject::new(&result, test.counted_ms());
        self.results.add(test.part, &start.started_at, weighted);
        if test.part == PeriodPartEnum::Now {
            for (key, samples) in test.spots(self.vocabulary) {
                self.spots.entry(key).or_default().add(samples);
            }
        }
    }

    pub(crate) fn statistics(self) -> StatisticsValueObject {
        let table = |kind: PracticeKindEnum| {
            let of_kind = self.spots.iter().filter(|(key, _)| key.kind == kind);
            SpotTableValueObject::from_samples(of_kind.map(|(key, &sum)| (key, sum)).collect())
        };
        StatisticsValueObject {
            tests: self.results.count(),
            letters: table(PracticeKindEnum::Letters),
            combinations: table(PracticeKindEnum::Combinations),
            words: table(PracticeKindEnum::Words),
            progress: self
                .results
                .progress(self.tests.question(), FiguresValueObject::of_tests),
        }
    }
}

#[cfg(test)]
#[path = "statistics_entity_test.rs"]
mod statistics_entity_test;
