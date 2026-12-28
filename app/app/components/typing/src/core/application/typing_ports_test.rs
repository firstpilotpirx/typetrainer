use std::sync::Arc;

use async_trait::async_trait;

use super::TypingPorts;
use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::application::word_list_error::WordListError;
use crate::core::application::word_list_repository::WordListRepository;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

#[derive(Debug)]
struct Everything;

#[async_trait]
impl WordListRepository for Everything {
    async fn load(&self) -> Result<WordListValueObject, WordListError> {
        WordListValueObject::from_entries(["their"]).ok_or(WordListError::Empty {
            file: String::new(),
        })
    }
}

#[async_trait]
impl JournalRepository for Everything {
    async fn typed_tests(&self) -> Result<Vec<TestWordsValueObject>, JournalError> {
        Ok(Vec::new())
    }
}

impl RandomService for Everything {
    fn number(&self) -> Result<u64, RandomError> {
        Ok(1)
    }
}

#[test]
fn a_copy_of_the_ports_reaches_the_same_things() {
    let one = Arc::new(Everything);
    let ports = TypingPorts {
        words: one.clone(),
        journal: one.clone(),
        random: one,
    };

    let copy = ports.clone();

    assert!(Arc::ptr_eq(&ports.words, &copy.words));
    assert!(Arc::ptr_eq(&ports.journal, &copy.journal));
    assert_eq!(copy.random.number(), Ok(1));
}
