use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::{
    PracticeCatalogueValueObject, PracticeError, RandomService, StartTestError, StartTestUseCase,
    TestHistoryAggregateRoot, WordListValueObject,
};
use crate::core::application::random_error::RandomError;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::lib_test::{self, WHOLE, length, practice, presses, start_of_text};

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

const RIVERS: &str = "river river river river river";
const TYPED_RIVERS: &str = "x⌫river river x⌫river river x⌫river";
const GAP_MS: u32 = 100;

/// A trainer of a few words whose user often mistypes the first letter of "river".
fn with_mistakes() -> StartTestUseCase {
    let list = WordListValueObject::from_entries(["river", "moon", "table", "best"]).unwrap();
    let mut history = TestHistoryAggregateRoot::new(&list);
    let test = TestIdValueObject::from_numbers(1, 1);
    history.apply(JournalRecordEnum::TestStarted {
        test: test.clone(),
        start: start_of_text("2026-01-31", RIVERS),
    });
    for key in presses(RIVERS, TYPED_RIVERS, GAP_MS) {
        let test = test.clone();
        history.apply(JournalRecordEnum::Key { test, key });
    }
    history.apply(JournalRecordEnum::TestFinished {
        test,
        ending: WHOLE,
    });
    let catalogue = Arc::new(PracticeCatalogueValueObject::from_list(&list));
    let history = Arc::new(Mutex::new(history));
    StartTestUseCase::new(
        list,
        catalogue,
        history,
        Arc::new(CountingRandom::default()),
    )
}

#[test]
fn practice_by_mistakes_trains_the_mistakes_of_the_history() {
    let choice = practice(PracticeKindEnum::Letters, "all", &[]).by_mistakes();

    let test = with_mistakes().execute(length(60), Some(choice)).unwrap();

    let picked = practice(PracticeKindEnum::Letters, "all", &["r"]).by_mistakes();
    assert_eq!(test.practice(), Some(&picked));
    let words = test.words().words();
    let rivers = words.iter().filter(|word| *word == "river").count();
    assert_eq!((words[0].as_str(), rivers), ("rrrr", 140));
}

#[test]
fn named_mistakes_are_trained_as_they_are() {
    let choice = practice(PracticeKindEnum::Letters, "home-row", &["b"]).by_mistakes();

    let test = with_mistakes().execute(length(60), Some(choice.clone()));

    assert_eq!(test.unwrap().practice(), Some(&choice));
}

#[test]
fn a_group_without_mistakes_gives_no_practice() {
    let refused = |group| {
        let choice = practice(PracticeKindEnum::Letters, group, &[]).by_mistakes();
        let answer = with_mistakes().execute(length(60), Some(choice));
        answer.map(|_| ()).unwrap_err()
    };
    let group = |group: &str| group.to_owned();

    assert_eq!(
        refused("home-row"),
        StartTestError::Practice(PracticeError::NoMistakes {
            group: group("home-row")
        })
    );
    assert_eq!(
        refused("feet"),
        StartTestError::Practice(PracticeError::UnknownGroup {
            group: group("feet")
        })
    );
}
