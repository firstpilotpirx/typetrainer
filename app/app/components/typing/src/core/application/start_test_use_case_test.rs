use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::{
    PracticeCatalogueValueObject, PracticeError, RandomError, RandomService, StartTestError,
    StartTestUseCase, TestHistoryAggregateRoot, TestIdValueObject, WordListValueObject,
};
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::lib_test::{self, length, practice};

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

fn use_case(
    size: usize,
    history: &Arc<Mutex<TestHistoryAggregateRoot>>,
    random: Arc<dyn RandomService>,
) -> StartTestUseCase {
    let list = list(size);
    let catalogue = Arc::new(PracticeCatalogueValueObject::from_list(&list));
    StartTestUseCase::new(list, catalogue, Arc::clone(history), random)
}

#[test]
fn every_test_has_its_own_id_and_words() {
    let start = use_case(1000, &Arc::default(), Arc::new(CountingRandom::default()));

    let first = start.execute(length(60), None).unwrap();
    let second = start.execute(length(60), None).unwrap();

    assert_eq!(first.length(), length(60));
    assert_eq!(first.words().words().len(), 300);
    assert_ne!(first.id(), second.id());
    assert_ne!(first.words(), second.words());
}

#[test]
fn words_that_become_recent_are_avoided_from_then_on() {
    let shared: Arc<Mutex<TestHistoryAggregateRoot>> = Arc::default();
    let start = use_case(301, &shared, Arc::new(CountingRandom::default()));
    shared
        .lock()
        .unwrap()
        .apply(JournalRecordEnum::TestStarted {
            test: TestIdValueObject::from_numbers(9, 9),
            start: lib_test::start("word7"),
        });

    let test = start.execute(length(60), None).unwrap();

    assert!(!test.words().words().iter().any(|held| held == "word7"));
}

#[test]
fn without_random_numbers_there_is_no_test() {
    let start = use_case(1, &Arc::default(), Arc::new(NoRandom));

    assert!(start.execute(length(60), None).is_err());
}

#[test]
fn practice_holds_what_was_chosen_and_says_so() {
    let start = use_case(10, &Arc::default(), Arc::new(CountingRandom::default()));
    let choice = practice(PracticeKindEnum::Numbers, "all", &["7"]);

    let test = start.execute(length(60), Some(choice.clone())).unwrap();

    assert_eq!(test.practice(), Some(&choice));
    assert_eq!(test.words().words().len(), 300);
    assert!(
        test.words()
            .words()
            .concat()
            .chars()
            .all(|held| held == '7')
    );
}

#[test]
fn a_group_without_words_gives_no_practice() {
    let start = use_case(10, &Arc::default(), Arc::new(CountingRandom::default()));
    let choice = practice(PracticeKindEnum::Words, "long", &[]);

    let refused = start.execute(length(60), Some(choice)).map(|_| ());

    assert_eq!(
        refused,
        Err(StartTestError::Practice(PracticeError::NoWord))
    );
}
