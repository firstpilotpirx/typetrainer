//! Counts the progress of the weak spots while the journal is read.

use super::spot_courses_value_object::{SpotCoursesValueObject, WEAK_KINDS};
use super::weak_moments_value_object::WeakMomentsValueObject;
use super::weak_progress_value_object::WeakProgressValueObject;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::statistics::chosen_tests_entity::ChosenTestsEntity;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::period_part_enum::PeriodPartEnum;
use crate::core::domain::statistics::period_sums_value_object::PeriodSumsValueObject;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::core::domain::weakspot::vocabulary_value_object::VocabularyValueObject;

/// Every finished test so far, before the period and in it. It is shown every fact of the
/// journal, the oldest first.
#[derive(Debug)]
pub(crate) struct WeakProgressEntity<'a> {
    vocabulary: &'a VocabularyValueObject,
    question: StatisticsQuestionValueObject,
    tests: ChosenTestsEntity,
    courses: SpotCoursesValueObject,
    moments: WeakMomentsValueObject,
}

impl<'a> WeakProgressEntity<'a> {
    pub(crate) fn new(
        question: StatisticsQuestionValueObject,
        vocabulary: &'a VocabularyValueObject,
    ) -> Self {
        // WHY: a spot is judged over everything typed until a day, also long before the period.
        let everything = StatisticsQuestionValueObject {
            period: PeriodEnum::All,
            ..question
        };
        Self {
            vocabulary,
            question,
            tests: ChosenTestsEntity::new(everything),
            courses: SpotCoursesValueObject::default(),
            moments: WeakMomentsValueObject::new(question.period == PeriodEnum::Day),
        }
    }

    /// Takes in the next fact; an unfinished test counts nothing.
    pub(crate) fn apply(&mut self, record: JournalRecordEnum) {
        let Some(test) = self.tests.apply(record) else {
            return;
        };
        let started_at = &test.typed.start().started_at;
        let day = started_at.day();
        let first = self.question.first_day();
        if first.is_some() && day > self.question.today {
            return;
        }
        let samples = self.courses.numbered(test.spots(self.vocabulary));
        if first.is_some_and(|first| day < first) {
            self.courses.add_before(day, samples);
        } else {
            self.moments.add(started_at, samples);
        }
    }

    pub(crate) fn progress(self) -> WeakProgressValueObject {
        let Self {
            question,
            mut courses,
            moments,
            ..
        } = self;
        let mut weak = PeriodSumsValueObject::default();
        courses.begin_period();
        for (day, held) in moments.days() {
            for moment in held {
                let counts = courses.add(day, moment.samples);
                weak.add(PeriodPartEnum::Now, &moment.start, counts);
            }
            courses.end_day();
        }
        let [letters, combinations, words] = WEAK_KINDS.map(|kind| {
            let of_kind = |counts: &[usize; WEAK_KINDS.len()]| {
                let mut counts = counts.iter().zip(WEAK_KINDS);
                counts.find_map(|(&count, of)| (of == kind).then_some(count))
            };
            let points = weak.points(question, |held| held.last().and_then(of_kind));
            courses.of_kind(kind, points)
        });
        WeakProgressValueObject {
            letters,
            combinations,
            words,
        }
    }
}

#[cfg(test)]
#[path = "weak_progress_entity_test.rs"]
mod weak_progress_entity_test;
