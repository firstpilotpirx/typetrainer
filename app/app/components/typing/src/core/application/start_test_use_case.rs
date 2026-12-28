//! Gives the user a new test.

use std::sync::{Arc, Mutex, PoisonError};

use super::random_error::RandomError;
use super::random_service::RandomService;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::recent_words_value_object::RecentWordsValueObject;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::typing_test_entity::TypingTestEntity;
use crate::core::domain::word_choice_policy::WordChoicePolicy;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// Makes tests of random words that were not typed lately.
#[derive(Debug)]
pub(crate) struct StartTestUseCase {
    list: WordListValueObject,
    recent: Arc<Mutex<RecentWordsValueObject>>,
    random: Arc<dyn RandomService>,
}

impl StartTestUseCase {
    pub(crate) fn new(
        list: WordListValueObject,
        recent: Arc<Mutex<RecentWordsValueObject>>,
        random: Arc<dyn RandomService>,
    ) -> Self {
        Self {
            list,
            recent,
            random,
        }
    }

    pub(crate) fn execute(&self, length: TestLengthEnum) -> Result<TypingTestEntity, RandomError> {
        let id = TestIdValueObject::from_numbers(self.random.number()?, self.random.number()?);
        let mut order = RandomOrderDomainService::new(self.random.number()?);
        let recent = self
            .recent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let words = WordChoicePolicy::choose(&self.list, &recent, length.word_count(), &mut order);
        Ok(TypingTestEntity::new(id, length, words))
    }
}

#[cfg(test)]
#[path = "start_test_use_case_test.rs"]
mod start_test_use_case_test;
