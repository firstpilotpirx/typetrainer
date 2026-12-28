use std::sync::Arc;

use async_trait::async_trait;

use super::TypingPorts;
use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::application::word_list_error::WordListError;
use crate::core::application::word_list_repository::WordListRepository;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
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

impl JournalRepository for Everything {
    fn replay(&self, _show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        Ok(())
    }

    fn append(&self, _records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        Ok(())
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
