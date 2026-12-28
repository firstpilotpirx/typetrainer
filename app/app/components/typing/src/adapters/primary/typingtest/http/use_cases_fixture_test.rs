//! The use cases on a computer that takes every record and always draws the same number.

use std::sync::Arc;

use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::word_list_value_object::WordListValueObject;

#[derive(Debug)]
struct Outside;

impl JournalRepository for Outside {
    fn replay(&self, _show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        Ok(())
    }

    fn append(&self, _records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        Ok(())
    }
}

impl RandomService for Outside {
    fn number(&self) -> Result<u64, RandomError> {
        Ok(1)
    }
}

pub(crate) fn use_cases() -> Arc<TypingUseCases> {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let history = <_>::default();
    Arc::new(TypingUseCases::new(
        list,
        history,
        Arc::new(Outside),
        Arc::new(Outside),
    ))
}
