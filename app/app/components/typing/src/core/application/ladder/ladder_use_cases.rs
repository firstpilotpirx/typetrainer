//! Everything the user can do with practice by steps.

use std::sync::{Arc, Mutex};

use super::add_line_use_case::AddLineUseCase;
use super::show_ladder_use_case::ShowLadderUseCase;
use super::start_ladder_use_case::StartLadderUseCase;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::random_service::RandomService;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;

/// The use cases of practice by steps around the shared history.
#[derive(Debug)]
pub(crate) struct LadderUseCases {
    pub(crate) show: ShowLadderUseCase,
    pub(crate) start: StartLadderUseCase,
    pub(crate) add_line: AddLineUseCase,
}

impl LadderUseCases {
    pub(crate) fn new(
        catalogue: &Arc<PracticeCatalogueValueObject>,
        history: &Arc<Mutex<TestHistoryAggregateRoot>>,
        journal: &Arc<dyn JournalRepository>,
        random: &Arc<dyn RandomService>,
    ) -> Self {
        Self {
            show: ShowLadderUseCase::new(Arc::clone(history)),
            start: StartLadderUseCase::new(
                Arc::clone(catalogue),
                Arc::clone(history),
                Arc::clone(random),
            ),
            add_line: AddLineUseCase::new(
                Arc::clone(catalogue),
                Arc::clone(history),
                Arc::clone(journal),
                Arc::clone(random),
            ),
        }
    }
}

#[cfg(test)]
#[path = "ladder_use_cases_test.rs"]
mod ladder_use_cases_test;
