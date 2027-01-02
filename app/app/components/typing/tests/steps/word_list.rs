use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use typing::{
    JournalRecordEnum, StartTimeValueObject, StartTypingError, TestIdValueObject,
    TestLengthValueObject, TestStartValueObject, TestWordsValueObject, TypingConfig, TypingPorts,
};

use crate::support::call_json::call_json;
use crate::support::fake_journal_repository::FakeJournalRepository;
use crate::support::fake_random_service::FakeRandomService;
use crate::support::fake_word_list_repository::FakeWordListRepository;
use crate::{TypingWorld, journal_folder};

const BUILT_IN: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/words/words.txt"));
const LAST_TESTS: usize = 10;
const WORDS_OF_A_TEST: usize = 300;

pub(super) fn made_up(count: usize) -> Vec<String> {
    (0..count).map(|number| format!("word{number}")).collect()
}

pub(super) fn built_in() -> Vec<String> {
    built_in_frequencies().into_keys().collect()
}

fn built_in_frequencies() -> BTreeMap<String, u64> {
    let lines = BUILT_IN.lines();
    lines
        .map(|line| {
            let (word, frequency) = line.split_once('\t').unwrap();
            (word.to_owned(), frequency.parse().unwrap())
        })
        .collect()
}

fn journal(recent: &[String]) -> Arc<FakeJournalRepository> {
    let tests = recent.chunks(recent.len().div_ceil(LAST_TESTS).max(1));
    let records = (0..)
        .zip(tests)
        .map(|(number, words)| JournalRecordEnum::TestStarted {
            test: TestIdValueObject::from_numbers(u64::MAX, number),
            start: TestStartValueObject {
                length: TestLengthValueObject::from_seconds(60).unwrap(),
                started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
                words: TestWordsValueObject::new(words.to_vec()),
                practice: None,
                steps: None,
            },
        });
    Arc::new(FakeJournalRepository {
        records: Mutex::new(records.collect()),
        ..FakeJournalRepository::default()
    })
}

#[given("the settings name no word list")]
pub(super) fn no_word_list(world: &mut TypingWorld) {
    world.list = built_in();
    world.storage.frequencies = built_in_frequencies();
}

/// The user's own list; no word of it is more frequent than another.
#[given("the user's own word list")]
fn users_own_list(world: &mut TypingWorld) {
    world.list = built_in();
}

#[given(expr = "a word list of {int} words")]
fn short_word_list(world: &mut TypingWorld, count: usize) {
    world.list = made_up(count);
}

#[given(expr = "the user typed {int} of them in the last 10 tests")]
fn typed_words(world: &mut TypingWorld, count: usize) {
    world.recent = world.list[..count].to_vec();
}

#[given(expr = "the settings name a file with {int} words")]
fn own_list(world: &mut TypingWorld, count: usize) {
    world.list = made_up(count);
    name_file(world, Some(&world.list.join("\n")));
}

#[given("the settings name a file that is missing")]
fn missing_file(world: &mut TypingWorld) {
    name_file(world, None);
}

#[given("the settings name a file that holds no word")]
fn empty_file(world: &mut TypingWorld) {
    name_file(world, Some("\n  \n"));
}

fn name_file(world: &mut TypingWorld, text: Option<&str>) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("my-words.txt");
    if let Some(text) = text {
        std::fs::write(&file, text).unwrap();
    }
    world.words_file = Some(file);
    world.storage.folder = Some(folder);
}

#[when("the user starts the trainer")]
pub(super) async fn start_trainer(world: &mut TypingWorld) {
    let config = TypingConfig {
        words_file: world.words_file.clone(),
        journal_folder: journal_folder(world),
    };
    world.started = Some(config.build().await);
}

#[when("the user starts a test")]
async fn start_test(world: &mut TypingWorld) {
    start_trainer(world).await;
    read_new_test(world).await;
}

#[when("a new test starts")]
async fn new_test(world: &mut TypingWorld) {
    if world.words_file.is_some() {
        start_trainer(world).await;
    } else {
        start_in_memory(world).await;
    }
    read_new_test(world).await;
}

/// A trainer without a disk, with the words of the scenario and those typed before.
pub(super) async fn start_in_memory(world: &mut TypingWorld) {
    world.storage.journal = journal(&world.recent);
    let frequencies = &world.storage.frequencies;
    let words = world.list.iter().map(|word| {
        let frequency = frequencies.get(word).copied().unwrap_or(1);
        (word.clone(), frequency)
    });
    let ports = TypingPorts {
        words: Arc::new(FakeWordListRepository(words.collect())),
        journal: world.storage.journal.clone(),
        random: Arc::new(FakeRandomService::default()),
        page_settings: world.storage.page_settings.clone(),
        today: world.storage.today.clone(),
    };
    world.started = Some(TypingConfig::connect(ports).await);
}

pub(super) async fn read_new_test(world: &mut TypingWorld) {
    let Some(Ok(router)) = &world.started else {
        panic!("the trainer did not start: {:?}", world.started);
    };
    let body = r#"{"seconds":60}"#.to_owned();
    let (status, answer) = call_json(router, Method::POST, "/api/tests", body).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    world.test = serde_json::from_value(answer["words"].clone()).unwrap();
}

fn assert_all_listed(world: &TypingWorld) {
    let list: BTreeSet<&String> = world.list.iter().collect();
    assert_eq!(world.test.len(), WORDS_OF_A_TEST);
    let foreign: Vec<&String> = world
        .test
        .iter()
        .filter(|word| !list.contains(word))
        .collect();
    assert!(foreign.is_empty(), "{foreign:?}");
}

#[then("every word of the test is in the built-in list")]
fn all_built_in(world: &mut TypingWorld) {
    assert_all_listed(world);
}

#[then("every word of the test comes from that file")]
fn all_from_the_file(world: &mut TypingWorld) {
    assert_all_listed(world);
}

#[then("none of these words is in it")]
fn no_recent_word(world: &mut TypingWorld) {
    assert_eq!(world.test.len(), WORDS_OF_A_TEST);
    assert!(!world.test.iter().any(|word| world.recent.contains(word)));
}

#[then("every other word is in it")]
fn every_other_word(world: &mut TypingWorld) {
    let mut others = world
        .list
        .iter()
        .filter(|word| !world.recent.contains(word));
    assert_eq!(world.test.len(), WORDS_OF_A_TEST);
    assert!(others.all(|word| world.test.contains(word)));
}

#[then("no word of the test repeats")]
fn no_repeat(world: &mut TypingWorld) {
    let different: BTreeSet<&String> = world.test.iter().collect();
    assert_eq!(different.len(), world.test.len());
}

#[then("the start fails and names the file and the setting")]
fn start_fails(world: &mut TypingWorld) {
    let Some(Err(error @ StartTypingError::WordList(_))) = &world.started else {
        panic!("the trainer started: {:?}", world.started);
    };
    let file = world.words_file.as_ref().unwrap().display().to_string();
    let text = error.to_string();
    assert!(
        text.contains(&file) && text.contains("words_file"),
        "{text}"
    );
}
