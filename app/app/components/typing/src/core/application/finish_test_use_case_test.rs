use std::sync::{Arc, Mutex};

use super::FinishTestUseCase;
use crate::core::application::finish_test_error::FinishTestError;
use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

/// Takes as many records as it has room for.
#[derive(Debug)]
struct SmallJournal(Mutex<usize>);

impl JournalRepository for SmallJournal {
    fn replay(&self, _show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        Ok(())
    }

    fn append(&self, records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        let mut room = self.0.lock().unwrap();
        *room = room
            .checked_sub(records.len())
            .ok_or_else(|| JournalError {
                folder: "journal".to_owned(),
                reason: "full".to_owned(),
            })?;
        Ok(())
    }
}

fn test_id() -> TestIdValueObject {
    TestIdValueObject::from_numbers(1, 1)
}

/// The use case with one begun test and room for so many records.
fn finish(room: usize) -> FinishTestUseCase {
    let mut history = TestHistoryAggregateRoot::default();
    history.apply(JournalRecordEnum::TestStarted {
        test: test_id(),
        start: TestStartValueObject {
            length: TestLengthEnum::Short,
            started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
            words: TestWordsValueObject::new(vec!["their".to_owned()]),
        },
    });
    let journal = Arc::new(SmallJournal(Mutex::new(room)));
    FinishTestUseCase::new(Arc::new(Mutex::new(history)), journal)
}

fn ending(elapsed_ms: u32) -> TestEndingValueObject {
    TestEndingValueObject {
        ended: TestEndEnum::Stopped,
        elapsed_ms,
    }
}

#[test]
fn a_test_ends_once_and_keeps_its_first_results() {
    let finish = finish(1);

    let first = finish.execute(&test_id(), ending(10_000)).unwrap();
    let second = finish.execute(&test_id(), ending(20_000)).unwrap();

    assert_eq!(first.speed_by_time.len(), 2);
    assert_eq!(first, second);
}

#[test]
fn an_unknown_test_cannot_end() {
    let other = TestIdValueObject::from_numbers(2, 2);

    let error = finish(1).execute(&other, ending(10_000)).unwrap_err();

    assert_eq!(error, FinishTestError::UnknownTest);
}

#[test]
fn an_end_that_is_not_written_is_an_error() {
    let error = finish(0).execute(&test_id(), ending(10_000)).unwrap_err();

    assert!(matches!(error, FinishTestError::Journal(_)), "{error}");
}
