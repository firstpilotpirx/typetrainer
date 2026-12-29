//! Gives the user a new test or practice.

use std::sync::{Arc, Mutex, PoisonError};

use super::random_error::RandomError;
use super::random_service::RandomService;
use super::start_test_error::StartTestError;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::practice::practice_error::PracticeError;
use crate::core::domain::practice::practice_text_domain_service::PracticeTextDomainService;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::recent_words_value_object::RecentWordsValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::typing_test_entity::TypingTestEntity;
use crate::core::domain::word_choice_policy::WordChoicePolicy;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// Makes tests of random words that were not typed lately, and practice of what the user chose.
#[derive(Debug)]
pub(crate) struct StartTestUseCase {
    list: WordListValueObject,
    catalogue: Arc<PracticeCatalogueValueObject>,
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    random: Arc<dyn RandomService>,
}

impl StartTestUseCase {
    pub(crate) fn new(
        list: WordListValueObject,
        catalogue: Arc<PracticeCatalogueValueObject>,
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
        random: Arc<dyn RandomService>,
    ) -> Self {
        Self {
            list,
            catalogue,
            history,
            random,
        }
    }

    pub(crate) fn execute(
        &self,
        length: TestLengthValueObject,
        practice: Option<PracticeChoiceValueObject>,
    ) -> Result<TypingTestEntity, StartTestError> {
        let id = self.new_id()?;
        let mut order = RandomOrderDomainService::new(self.random.number()?);
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let words = self.words(practice.as_ref(), length, history.recent(), &mut order)?;
        let test = TypingTestEntity::new(id, length, words, practice);
        history.offer(test.clone());
        Ok(test)
    }

    fn words(
        &self,
        practice: Option<&PracticeChoiceValueObject>,
        length: TestLengthValueObject,
        recent: &RecentWordsValueObject,
        order: &mut RandomOrderDomainService,
    ) -> Result<TestWordsValueObject, PracticeError> {
        let count = length.word_count();
        match practice {
            Some(choice) => PracticeTextDomainService::write(&self.catalogue, choice, count, order),
            None => Ok(WordChoicePolicy::choose(&self.list, recent, count, order)),
        }
    }

    fn new_id(&self) -> Result<TestIdValueObject, RandomError> {
        let (high, low) = (self.random.number()?, self.random.number()?);
        Ok(TestIdValueObject::from_numbers(high, low))
    }
}

#[cfg(test)]
#[path = "start_test_use_case_test.rs"]
mod start_test_use_case_test;
