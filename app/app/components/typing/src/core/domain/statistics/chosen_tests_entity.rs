//! The tests a question is about, while the journal is read.

use std::collections::{HashMap, HashSet};

use super::chosen_test_value_object::ChosenTestValueObject;
use super::period_part_enum::PeriodPartEnum;
use super::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::unfinished_test_entity::UnfinishedTestEntity;

/// Holds the keys of a test only until its end, and none of a test the question is not about.
#[derive(Debug)]
pub(crate) struct ChosenTestsEntity {
    question: StatisticsQuestionValueObject,
    unfinished: HashMap<TestIdValueObject, (PeriodPartEnum, UnfinishedTestEntity)>,
    finished: HashSet<TestIdValueObject>,
}

impl ChosenTestsEntity {
    pub(crate) fn new(question: StatisticsQuestionValueObject) -> Self {
        Self {
            question,
            unfinished: HashMap::new(),
            finished: HashSet::new(),
        }
    }

    pub(crate) fn question(&self) -> StatisticsQuestionValueObject {
        self.question
    }

    /// Takes in the next fact of the journal and gives back the test it finished.
    pub(crate) fn apply(&mut self, record: JournalRecordEnum) -> Option<ChosenTestValueObject> {
        match record {
            JournalRecordEnum::TestStarted { test, start } => {
                let part = self.question.part(&start)?;
                if !self.finished.contains(&test) {
                    self.unfinished
                        .entry(test)
                        .or_insert_with(|| (part, UnfinishedTestEntity::new(start)));
                }
                None
            }
            record @ (JournalRecordEnum::Key { .. } | JournalRecordEnum::LineAdded { .. }) => {
                self.unfinished.get_mut(record.test())?.1.take(record);
                None
            }
            JournalRecordEnum::TestFinished { test, ending } => {
                let (part, typed) = self.unfinished.remove(&test)?;
                self.finished.insert(test.clone());
                Some(ChosenTestValueObject {
                    test,
                    part,
                    typed,
                    ending,
                })
            }
        }
    }
}

#[cfg(test)]
#[path = "chosen_tests_entity_test.rs"]
mod chosen_tests_entity_test;
