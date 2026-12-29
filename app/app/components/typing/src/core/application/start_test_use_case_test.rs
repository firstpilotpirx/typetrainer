use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::{
    RandomError, RandomService, StartTestUseCase, TestHistoryAggregateRoot, TestIdValueObject,
    TestLengthEnum, WordListValueObject,
};
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::lib_test;

#[derive(Debug, Default)]
struct CountingRandom(AtomicU64);

impl RandomService for CountingRandom {
    fn number(&self) -> Result<u64, RandomError> {
        Ok(self.0.fetch_add(1, Ordering::Relaxed))
    }
}

#[derive(Debug)]
struct NoRandom;

impl RandomService for NoRandom {
    fn number(&self) -> Result<u64, RandomError> {
        Err(RandomError {
            reason: "none".to_owned(),
        })
    }
}

fn list(size: usize) -> WordListValueObject {
    let words: Vec<String> = (0..size).map(|number| format!("word{number}")).collect();
    WordListValueObject::from_entries(words.iter().map(String::as_str)).unwrap()
}

#[test]
fn every_test_has_its_own_id_and_words() {
    let start = StartTestUseCase::new(
        list(1000),
        Arc::default(),
        Arc::new(CountingRandom::default()),
    );

    let first = start.execute(TestLengthEnum::Short).unwrap();
    let second = start.execute(TestLengthEnum::Short).unwrap();

    assert_eq!(first.length(), TestLengthEnum::Short);
    assert_eq!(first.words().words().len(), 300);
    assert_ne!(first.id(), second.id());
    assert_ne!(first.words(), second.words());
}

#[test]
fn words_that_become_recent_are_avoided_from_then_on() {
    let shared: Arc<Mutex<TestHistoryAggregateRoot>> = Arc::default();
    let start = StartTestUseCase::new(
        list(301),
        Arc::clone(&shared),
        Arc::new(CountingRandom::default()),
    );
    shared
        .lock()
        .unwrap()
        .apply(JournalRecordEnum::TestStarted {
            test: TestIdValueObject::from_numbers(9, 9),
            start: lib_test::start("word7"),
        });

    let test = start.execute(TestLengthEnum::Short).unwrap();

    assert!(!test.words().words().iter().any(|held| held == "word7"));
}

#[test]
fn without_random_numbers_there_is_no_test() {
    let start = StartTestUseCase::new(list(1), Arc::default(), Arc::new(NoRandom));

    assert!(start.execute(TestLengthEnum::Short).is_err());
}
