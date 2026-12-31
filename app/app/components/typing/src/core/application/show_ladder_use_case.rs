//! Shows which mistakes practice by steps would train.

use std::sync::{Arc, Mutex, PoisonError};

use crate::core::domain::ladder::ladder_pick_policy::LadderPickPolicy;
use crate::core::domain::ladder::ladder_wish_enum::LadderWishEnum;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;

/// Picks from the finished tests.
#[derive(Debug)]
pub(crate) struct ShowLadderUseCase {
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
}

impl ShowLadderUseCase {
    pub(crate) fn new(history: Arc<Mutex<TestHistoryAggregateRoot>>) -> Self {
        Self { history }
    }

    /// The mistakes a wish picks now, in the order to show.
    pub(crate) fn execute(&self, wish: LadderWishEnum) -> SpotListValueObject {
        let history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        LadderPickPolicy::pick(history.spots(), wish)
    }
}

#[cfg(test)]
#[path = "show_ladder_use_case_test.rs"]
mod show_ladder_use_case_test;
