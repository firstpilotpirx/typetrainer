use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::StartTestUseCase;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::domain::recent_words_value_object::RecentWordsValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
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

fn recent(word: &str) -> RecentWordsValueObject {
    RecentWordsValueObject::of(vec![TestWordsValueObject::new(vec![word.to_owned()])])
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
    let shared = Arc::new(Mutex::new(recent("word0")));
    let start = StartTestUseCase::new(
        list(301),
        Arc::clone(&shared),
        Arc::new(CountingRandom::default()),
    );
    let holds = |word: &str| {
        let test = start.execute(TestLengthEnum::Short).unwrap();
        test.words().words().iter().any(|held| held == word)
    };

    assert!(!holds("word0") && holds("word1"));
    *shared.lock().unwrap() = recent("word1");
    assert!(holds("word0") && !holds("word1"));
}

#[test]
fn without_random_numbers_there_is_no_test() {
    let start = StartTestUseCase::new(list(1), Arc::default(), Arc::new(NoRandom));

    assert!(start.execute(TestLengthEnum::Short).is_err());
}
