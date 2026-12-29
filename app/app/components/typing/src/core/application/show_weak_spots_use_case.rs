//! Gives the report about weak spots.

use std::sync::{Arc, Mutex, PoisonError};

use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::weakspot::weak_spot_report_value_object::WeakSpotReportValueObject;

/// Reports the weak spots over all finished tests.
#[derive(Debug)]
pub(crate) struct ShowWeakSpotsUseCase {
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
}

impl ShowWeakSpotsUseCase {
    pub(crate) fn new(history: Arc<Mutex<TestHistoryAggregateRoot>>) -> Self {
        Self { history }
    }

    pub(crate) fn execute(&self) -> WeakSpotReportValueObject {
        let history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        history.spots().report()
    }
}

#[cfg(test)]
#[path = "show_weak_spots_use_case_test.rs"]
mod show_weak_spots_use_case_test;
