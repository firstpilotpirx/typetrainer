//! Shows what practice by mistakes would train.

use std::sync::{Arc, Mutex, PoisonError};

use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;

/// Knows the groups for the word list in use and the mistakes of the user.
#[derive(Debug)]
pub(crate) struct ShowMistakesUseCase {
    catalogue: Arc<PracticeCatalogueValueObject>,
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
}

impl ShowMistakesUseCase {
    pub(crate) fn new(
        catalogue: Arc<PracticeCatalogueValueObject>,
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
    ) -> Self {
        Self { catalogue, history }
    }

    /// The worst mistakes of every group, in the order to show.
    pub(crate) fn execute(&self) -> Vec<(&PracticeGroupValueObject, SpotListValueObject)> {
        let history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let groups = self.catalogue.groups().iter();
        groups
            .map(|group| (group, history.spots().mistakes(group)))
            .collect()
    }
}

#[cfg(test)]
#[path = "show_mistakes_use_case_test.rs"]
mod show_mistakes_use_case_test;
