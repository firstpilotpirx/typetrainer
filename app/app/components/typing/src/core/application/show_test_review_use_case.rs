//! Gives the review of one test.

use std::sync::{Arc, Mutex, PoisonError};

use super::journal_error::JournalError;
use super::journal_repository::JournalRepository;
use crate::core::domain::review::reviewed_test_value_object::ReviewedTestValueObject;
use crate::core::domain::statistics::chosen_tests_entity::ChosenTestsEntity;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// Reviews one finished test from its keys in the journal.
#[derive(Debug)]
pub(crate) struct ShowTestReviewUseCase {
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    journal: Arc<dyn JournalRepository>,
}

impl ShowTestReviewUseCase {
    pub(crate) fn new(
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
        journal: Arc<dyn JournalRepository>,
    ) -> Self {
        Self { history, journal }
    }

    /// The review; an unknown or unfinished test has none.
    pub(crate) fn execute(
        &self,
        test: &TestIdValueObject,
    ) -> Result<Option<ReviewedTestValueObject>, JournalError> {
        // WHY: the history stays free for other calls while the journal is read.
        if !self.is_finished(test) {
            return Ok(None);
        }
        let mut tests = ChosenTestsEntity::new(StatisticsQuestionValueObject::EVERYTHING);
        let mut reviewed = None;
        self.journal.read(&mut |record| {
            if record.test() == test
                && let Some(test) = tests.apply(record)
            {
                reviewed = Some(ReviewedTestValueObject::of(&test));
            }
        })?;
        Ok(reviewed)
    }

    fn is_finished(&self, test: &TestIdValueObject) -> bool {
        let history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        history.result(test).is_some()
    }
}

#[cfg(test)]
#[path = "show_test_review_use_case_test.rs"]
mod show_test_review_use_case_test;
