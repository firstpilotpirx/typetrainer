use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::StartTestUseCase;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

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
            start: TestStartValueObject {
                length: TestLengthEnum::Short,
                started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
                words: TestWordsValueObject::new(vec!["word7".to_owned()]),
            },
        });

    let test = start.execute(TestLengthEnum::Short).unwrap();

    assert!(!test.words().words().iter().any(|held| held == "word7"));
}

#[test]
fn without_random_numbers_there_is_no_test() {
    let start = StartTestUseCase::new(list(1), Arc::default(), Arc::new(NoRandom));

    assert!(start.execute(TestLengthEnum::Short).is_err());
}
