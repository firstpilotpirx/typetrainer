//! Gives the results of a finished test.

use std::sync::{Arc, Mutex, PoisonError};

use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::typing_result_value_object::TypingResultValueObject;

/// Looks the results up.
#[derive(Debug)]
pub(crate) struct ShowResultsUseCase {
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
}

impl ShowResultsUseCase {
    pub(crate) fn new(history: Arc<Mutex<TestHistoryAggregateRoot>>) -> Self {
        Self { history }
    }

    /// The results; an unknown or unfinished test has none.
    pub(crate) fn execute(&self, test: &TestIdValueObject) -> Option<TypingResultValueObject> {
        let history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        history.result(test).cloned()
    }
}

#[cfg(test)]
#[path = "show_results_use_case_test.rs"]
mod show_results_use_case_test;
