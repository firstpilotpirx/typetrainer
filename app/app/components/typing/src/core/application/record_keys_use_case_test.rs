use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use super::{
    KeyBatchValueObject, RecordKeysError, RecordKeysUseCase, TestHistoryAggregateRoot,
    TestIdValueObject,
};
use crate::lib_test::{Outside, press, start};

fn test_id() -> TestIdValueObject {
    TestIdValueObject::from_numbers(1, 1)
}

/// Records one key with the start of its test.
fn send(record: &RecordKeysUseCase) -> Result<(), RecordKeysError> {
    record.execute(&test_id(), Some(start("their")), one_key())
}

fn one_key() -> KeyBatchValueObject {
    KeyBatchValueObject::from_keys(vec![press(0)]).unwrap()
}

#[test]
fn a_repeated_batch_is_not_written_again() {
    let journal: Arc<Outside> = Arc::default();
    let history: Arc<Mutex<TestHistoryAggregateRoot>> = Arc::default();
    let record = RecordKeysUseCase::new(Arc::clone(&history), journal.clone());

    for _ in 0..2 {
        assert_eq!(send(&record), Ok(()));
    }

    assert_eq!(journal.calls.load(Ordering::Relaxed), 1);
    assert_eq!(journal.records.load(Ordering::Relaxed), 2);
    assert!(history.lock().unwrap().recent().contains("their"));
}

#[test]
fn keys_that_could_not_be_written_can_be_sent_again() {
    let journal: Arc<Outside> = Arc::default();
    let record = RecordKeysUseCase::new(Arc::default(), journal.clone());

    journal.full.store(true, Ordering::Relaxed);
    let refused = send(&record);
    journal.full.store(false, Ordering::Relaxed);
    let taken = send(&record);

    assert!(matches!(refused, Err(RecordKeysError::Journal(_))));
    assert_eq!(taken, Ok(()));
    assert_eq!(journal.records.load(Ordering::Relaxed), 2);
}

#[test]
fn first_keys_without_a_start_write_nothing() {
    let journal: Arc<Outside> = Arc::default();
    let record = RecordKeysUseCase::new(Arc::default(), journal.clone());

    let refused = record.execute(&test_id(), None, one_key());

    assert_eq!(refused, Err(RecordKeysError::NoStart));
    assert_eq!(journal.calls.load(Ordering::Relaxed), 0);
}
