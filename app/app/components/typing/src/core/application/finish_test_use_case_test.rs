use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use super::{
    FinishTestError, FinishTestUseCase, TestEndingValueObject, TestHistoryAggregateRoot,
    TestIdValueObject,
};
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::lib_test::{Outside, start};

fn test_id() -> TestIdValueObject {
    TestIdValueObject::from_numbers(1, 1)
}

/// The use case with one begun test.
fn finish(journal: &Arc<Outside>) -> FinishTestUseCase {
    let mut history = TestHistoryAggregateRoot::default();
    history.apply(JournalRecordEnum::TestStarted {
        test: test_id(),
        start: start("their"),
    });
    FinishTestUseCase::new(Arc::new(Mutex::new(history)), journal.clone())
}

fn ending(elapsed_ms: u32) -> TestEndingValueObject {
    TestEndingValueObject {
        ended: TestEndEnum::Stopped,
        elapsed_ms,
    }
}

#[test]
fn a_test_ends_once_and_keeps_its_first_results() {
    let journal = Arc::default();
    let finish = finish(&journal);

    let first = finish.execute(&test_id(), ending(10_000)).unwrap();
    let second = finish.execute(&test_id(), ending(20_000)).unwrap();

    assert_eq!(first.speed_by_time.len(), 2);
    assert_eq!(first, second);
    assert_eq!(journal.records.load(Ordering::Relaxed), 1);
}

#[test]
fn an_unknown_test_cannot_end() {
    let other = TestIdValueObject::from_numbers(2, 2);

    let error = finish(&Arc::default())
        .execute(&other, ending(10_000))
        .unwrap_err();

    assert_eq!(error, FinishTestError::UnknownTest);
}

#[test]
fn an_end_that_is_not_written_is_an_error() {
    let journal: Arc<Outside> = Arc::default();
    journal.full.store(true, Ordering::Relaxed);

    let error = finish(&journal)
        .execute(&test_id(), ending(10_000))
        .unwrap_err();

    assert!(matches!(error, FinishTestError::Journal(_)), "{error}");
}
