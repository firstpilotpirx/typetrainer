use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::RecordKeysUseCase;
use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::record_keys_error::RecordKeysError;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::key_batch_value_object::KeyBatchValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;

/// Counts the calls and the records; refuses them while it is full.
#[derive(Debug, Default)]
struct CountingJournal {
    calls: AtomicUsize,
    records: AtomicUsize,
    full: AtomicBool,
}

impl JournalRepository for CountingJournal {
    fn replay(&self, _show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        Ok(())
    }

    fn append(&self, records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if self.full.load(Ordering::Relaxed) {
            return Err(JournalError {
                folder: "journal".to_owned(),
                reason: "full".to_owned(),
            });
        }
        self.records.fetch_add(records.len(), Ordering::Relaxed);
        Ok(())
    }
}

fn start() -> TestStartValueObject {
    TestStartValueObject {
        length: TestLengthEnum::Short,
        started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
        words: TestWordsValueObject::new(vec!["their".to_owned()]),
    }
}

fn one_key() -> KeyBatchValueObject {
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
    KeyBatchValueObject::from_keys(vec![key]).unwrap()
}

#[test]
fn a_repeated_batch_is_not_written_again() {
    let journal = Arc::new(CountingJournal::default());
    let history: Arc<Mutex<TestHistoryAggregateRoot>> = Arc::default();
    let record = RecordKeysUseCase::new(Arc::clone(&history), journal.clone());
    let test = TestIdValueObject::from_numbers(1, 1);

    for _ in 0..2 {
        assert_eq!(record.execute(&test, Some(start()), one_key()), Ok(()));
    }

    assert_eq!(journal.calls.load(Ordering::Relaxed), 1);
    assert_eq!(journal.records.load(Ordering::Relaxed), 2);
    assert!(history.lock().unwrap().recent().contains("their"));
}

#[test]
fn keys_that_could_not_be_written_can_be_sent_again() {
    let journal = Arc::new(CountingJournal::default());
    let record = RecordKeysUseCase::new(Arc::default(), journal.clone());
    let test = TestIdValueObject::from_numbers(1, 1);

    journal.full.store(true, Ordering::Relaxed);
    let refused = record.execute(&test, Some(start()), one_key());
    journal.full.store(false, Ordering::Relaxed);
    let taken = record.execute(&test, Some(start()), one_key());

    assert!(matches!(refused, Err(RecordKeysError::Journal(_))));
    assert_eq!(taken, Ok(()));
    assert_eq!(journal.records.load(Ordering::Relaxed), 2);
}

#[test]
fn first_keys_without_a_start_write_nothing() {
    let journal = Arc::new(CountingJournal::default());
    let record = RecordKeysUseCase::new(Arc::default(), journal.clone());
    let test = TestIdValueObject::from_numbers(1, 1);

    let refused = record.execute(&test, None, one_key());

    assert_eq!(refused, Err(RecordKeysError::NoStart));
    assert_eq!(journal.calls.load(Ordering::Relaxed), 0);
}
