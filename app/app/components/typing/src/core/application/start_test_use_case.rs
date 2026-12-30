//! Gives the user a new test or practice.

use std::sync::{Arc, Mutex, PoisonError};

use super::random_error::RandomError;
use super::random_service::RandomService;
use super::start_test_error::StartTestError;
use crate::core::domain::practice::mistake_text_domain_service::MistakeTextDomainService;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::practice::practice_error::PracticeError;
use crate::core::domain::practice::practice_text_domain_service::PracticeTextDomainService;
use crate::core::domain::practice::practice_way_enum::PracticeWayEnum;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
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
        let (practice, words) = self.write(practice, length, &history, &mut order)?;
        let test = TypingTestEntity::new(id, length, words, practice);
        history.offer(test.clone());
        Ok(test)
    }

    /// The practice with everything it trains, and the words of the test.
    fn write(
        &self,
        practice: Option<PracticeChoiceValueObject>,
        length: TestLengthValueObject,
        history: &TestHistoryAggregateRoot,
        order: &mut RandomOrderDomainService,
    ) -> Result<(Option<PracticeChoiceValueObject>, TestWordsValueObject), PracticeError> {
        let count = length.word_count();
        let Some(choice) = practice else {
            let words = WordChoicePolicy::choose(&self.list, history.recent(), count, order);
            return Ok((None, words));
        };
        let choice = self.with_mistakes(choice, history)?;
        let words = match choice.way() {
            PracticeWayEnum::Random => {
                PracticeTextDomainService::write(&self.catalogue, &choice, count, order)?
            }
            PracticeWayEnum::Mistakes => {
                MistakeTextDomainService::write(&self.catalogue, &choice, count, order)?
            }
        };
        Ok((Some(choice), words))
    }

    /// Picks the worst mistakes of the group for practice by mistakes that names none.
    fn with_mistakes(
        &self,
        choice: PracticeChoiceValueObject,
        history: &TestHistoryAggregateRoot,
    ) -> Result<PracticeChoiceValueObject, PracticeError> {
        if choice.way() == PracticeWayEnum::Random || !choice.chosen().is_empty() {
            return Ok(choice);
        }
        let mistakes = history.spots().mistakes(self.catalogue.group(&choice)?);
        let names = mistakes.spots().iter().map(|spot| spot.name().to_owned());
        let picked: Vec<String> = names.collect();
        if picked.is_empty() {
            return Err(PracticeError::NoMistakes {
                group: choice.group().to_owned(),
            });
        }
        Ok(choice.of_items(picked))
    }

    fn new_id(&self) -> Result<TestIdValueObject, RandomError> {
        let (high, low) = (self.random.number()?, self.random.number()?);
        Ok(TestIdValueObject::from_numbers(high, low))
    }
}

#[cfg(test)]
#[path = "start_test_use_case_test.rs"]
mod start_test_use_case_test;
