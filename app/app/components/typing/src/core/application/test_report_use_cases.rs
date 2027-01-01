//! What is told about one finished test beside its results.

use std::sync::{Arc, Mutex};

use super::journal_repository::JournalRepository;
use super::show_test_review_use_case::ShowTestReviewUseCase;
use super::show_test_weak_spots_use_case::ShowTestWeakSpotsUseCase;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;

/// The use cases that read the keys of one test again.
#[derive(Debug)]
pub(crate) struct TestReportUseCases {
    pub(crate) weak_spots: ShowTestWeakSpotsUseCase,
    pub(crate) review: ShowTestReviewUseCase,
}

impl TestReportUseCases {
    pub(crate) fn new(
        history: &Arc<Mutex<TestHistoryAggregateRoot>>,
        journal: &Arc<dyn JournalRepository>,
    ) -> Self {
        Self {
            weak_spots: ShowTestWeakSpotsUseCase::new(Arc::clone(history), Arc::clone(journal)),
            review: ShowTestReviewUseCase::new(Arc::clone(history), Arc::clone(journal)),
        }
    }
}

#[cfg(test)]
#[path = "test_report_use_cases_test.rs"]
mod test_report_use_cases_test;
