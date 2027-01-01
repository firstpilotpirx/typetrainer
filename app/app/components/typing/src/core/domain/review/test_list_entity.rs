//! Lists the tests of a period while the journal is read.

use std::cmp::Reverse;

use super::corrections_value_object::CorrectionsValueObject;
use super::reviewed_test_value_object::ReviewedTestValueObject;
use super::test_list_value_object::TestListValueObject;
use super::test_row_value_object::TestRowValueObject;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::statistics::chosen_tests_entity::ChosenTestsEntity;
use crate::core::domain::statistics::period_part_enum::PeriodPartEnum;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;

/// The finished tests so far. It is shown every fact of the journal, the oldest first.
#[derive(Debug)]
pub(crate) struct TestListEntity {
    tests: ChosenTestsEntity,
    rows: Vec<TestRowValueObject>,
    corrections: CorrectionsValueObject,
}

impl TestListEntity {
    pub(crate) fn new(question: StatisticsQuestionValueObject) -> Self {
        Self {
            tests: ChosenTestsEntity::new(question),
            rows: Vec::new(),
            corrections: CorrectionsValueObject::default(),
        }
    }

    /// Takes in the next fact; an unfinished test is not listed.
    pub(crate) fn apply(&mut self, record: JournalRecordEnum) {
        let test = self.tests.apply(record);
        if let Some(test) = test.filter(|test| test.part == PeriodPartEnum::Now) {
            let reviewed = ReviewedTestValueObject::of(&test);
            self.corrections.add(reviewed.review.corrections);
            self.rows.push(TestRowValueObject::new(test.test, reviewed));
        }
    }

    pub(crate) fn list(mut self) -> TestListValueObject {
        self.rows
            .sort_by_cached_key(|row| Reverse(row.started_at.instant()));
        TestListValueObject {
            count: self.rows.len(),
            corrections: self.corrections,
            rows: self.rows,
        }
    }
}

#[cfg(test)]
#[path = "test_list_entity_test.rs"]
mod test_list_entity_test;
