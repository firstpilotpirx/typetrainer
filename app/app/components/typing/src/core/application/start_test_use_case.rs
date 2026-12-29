//! Gives the user a new test.

use std::sync::{Arc, Mutex, PoisonError};

use super::random_error::RandomError;
use super::random_service::RandomService;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::typing_test_entity::TypingTestEntity;
use crate::core::domain::word_choice_policy::WordChoicePolicy;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// Makes tests of random words that were not typed lately.
#[derive(Debug)]
pub(crate) struct StartTestUseCase {
    list: WordListValueObject,
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    random: Arc<dyn RandomService>,
}

impl StartTestUseCase {
    pub(crate) fn new(
        list: WordListValueObject,
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
        random: Arc<dyn RandomService>,
    ) -> Self {
        Self {
            list,
            history,
            random,
        }
    }

    pub(crate) fn execute(
        &self,
        length: TestLengthValueObject,
    ) -> Result<TypingTestEntity, RandomError> {
        let id = TestIdValueObject::from_numbers(self.random.number()?, self.random.number()?);
        let mut order = RandomOrderDomainService::new(self.random.number()?);
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let words = WordChoicePolicy::choose(
            &self.list,
            history.recent(),
            length.word_count(),
            &mut order,
        );
        let test = TypingTestEntity::new(id, length, words);
        history.offer(test.clone());
        Ok(test)
    }
}

#[cfg(test)]
#[path = "start_test_use_case_test.rs"]
mod start_test_use_case_test;
