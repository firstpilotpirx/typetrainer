use std::sync::Arc;

use super::TypingUseCases;
use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::key_batch_value_object::KeyBatchValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;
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

#[test]
fn a_test_goes_through_all_use_cases() {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let cases = TypingUseCases::new(list, <_>::default(), Arc::new(Outside), Arc::new(Outside));
    let test = cases.start.execute(TestLengthEnum::Short).unwrap();
    let start = TestStartValueObject {
        length: test.length(),
        started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
        words: test.words().clone(),
    };
    let key = KeyEventValueObject {
        seq: 0,
        kind: KeyKindEnum::Press,
        at_ms: 0,
        expected: 't',
        typed: TypedKeyValueObject::from_text("t").unwrap(),
        place: KeyPlaceValueObject {
            word: 0,
            position: 0,
        },
        correction: false,
    };
    let keys = KeyBatchValueObject::from_keys(vec![key]).unwrap();
    let ending = TestEndingValueObject {
        ended: TestEndEnum::Time,
        elapsed_ms: 60_000,
    };

    cases.record.execute(test.id(), Some(start), keys).unwrap();
    let result = cases.finish.execute(test.id(), ending).unwrap();

    assert_eq!(result.speed, 200);
    assert_eq!(cases.show.execute(test.id()), Some(result));
}
