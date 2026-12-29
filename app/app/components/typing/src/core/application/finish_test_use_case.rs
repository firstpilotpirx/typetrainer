//! Ends a test.

use std::sync::{Arc, Mutex, PoisonError};

use super::finish_test_error::FinishTestError;
use super::journal_repository::JournalRepository;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::typing_result_value_object::TypingResultValueObject;

/// Records the end of a test once and gives its results.
#[derive(Debug)]
pub(crate) struct FinishTestUseCase {
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    journal: Arc<dyn JournalRepository>,
}

impl FinishTestUseCase {
    pub(crate) fn new(
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
        journal: Arc<dyn JournalRepository>,
    ) -> Self {
        Self { history, journal }
    }

    /// The results; a test that has ended keeps its first end.
    pub(crate) fn execute(
        &self,
        test: &TestIdValueObject,
        ending: TestEndingValueObject,
    ) -> Result<TypingResultValueObject, FinishTestError> {
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(record) = history.ended(test, ending) {
            self.journal.append(std::slice::from_ref(&record))?;
            history.apply(record);
        }
        history
            .result(test)
            .cloned()
            .ok_or(FinishTestError::UnknownTest)
    }
}

#[cfg(test)]
#[path = "finish_test_use_case_test.rs"]
mod finish_test_use_case_test;
