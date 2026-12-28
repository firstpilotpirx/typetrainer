use std::fs::{OpenOptions, Permissions};
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};
use typing::StartTypingError;

use super::typing_test::{begin_test, call, end_test, send_keys};
use super::word_list::start_trainer;
use crate::{TypingWorld, journal_folder};

const CUT_LINE: &str = r#"{"type":"key","v":1,"te"#;
const STEP_MS: u32 = 250;

fn journal_file(world: &mut TypingWorld) -> PathBuf {
    journal_folder(world).join("journal.jsonl")
}

fn journal_bytes(world: &mut TypingWorld) -> Vec<u8> {
    std::fs::read(journal_file(world)).unwrap_or_default()
}

/// Every line that can be read, the oldest first.
fn lines(world: &mut TypingWorld) -> Vec<Value> {
    let bytes = journal_bytes(world);
    let lines = bytes.split(|byte| *byte == b'\n');
    lines
        .filter_map(|line| serde_json::from_slice(line).ok())
        .collect()
}

/// The recorded keys of the present test, as the page sent them.
fn recorded_keys(world: &mut TypingWorld) -> Vec<Value> {
    let mut keys = lines(world);
    keys.retain(|line| line["type"] == "key" && line["test"] == world.id.as_str());
    for key in &mut keys {
        let fields = key.as_object_mut().unwrap();
        for own in ["type", "v", "test"] {
            assert!(fields.remove(own).is_some(), "{own}");
        }
    }
    keys
}

fn type_right(world: &mut TypingWorld, seconds: std::ops::Range<u32>) {
    for second in seconds {
        world.typist.letter(second * STEP_MS, true);
    }
}

async fn finish_a_test(world: &mut TypingWorld) {
    start_trainer(world).await;
    begin_test(world).await;
    type_right(world, 0..5);
    end_test(world).await;
}

#[given("the user typed letters, a mistake and its correction in a test")]
async fn typed_with_a_mistake(world: &mut TypingWorld) {
    start_trainer(world).await;
    begin_test(world).await;
    type_right(world, 0..3);
    world.typist.letter(4 * STEP_MS, false);
    world.typist.backspace(5 * STEP_MS);
    type_right(world, 6..9);
}

#[given("a journal with a finished test")]
async fn finished_test(world: &mut TypingWorld) {
    finish_a_test(world).await;
    world.first_test = (world.id.clone(), world.results.clone());
    world.journal_before = journal_bytes(world);
}

#[given("the user is typing a test")]
async fn typing(world: &mut TypingWorld) {
    start_trainer(world).await;
    begin_test(world).await;
    type_right(world, 0..4);
}

#[given("the journal ends with a line cut in the middle")]
async fn cut_line(world: &mut TypingWorld) {
    finished_test(world).await;
    let mut file = OpenOptions::new()
        .append(true)
        .open(journal_file(world))
        .unwrap();
    file.write_all(CUT_LINE.as_bytes()).unwrap();
}

#[given("the journal's folder cannot be written")]
fn closed_folder(world: &mut TypingWorld) {
    let folder = journal_folder(world);
    std::fs::create_dir(&folder).unwrap();
    std::fs::set_permissions(&folder, Permissions::from_mode(0o500)).unwrap();
}

#[when("the trainer is started again and another test is typed")]
async fn another_test(world: &mut TypingWorld) {
    finish_a_test(world).await;
}

#[when(expr = "the trainer stops and starts again with the first keys {word} before the test ends")]
async fn restart_in_a_test(world: &mut TypingWorld, state: String) {
    if state == "saved" {
        send_keys(world).await;
    }
    start_trainer(world).await;
    type_right(world, 4..8);
    end_test(world).await;
}

#[then("the journal holds each press and release in the order typed")]
fn every_key_in_order(world: &mut TypingWorld) {
    assert_eq!(recorded_keys(world), world.typist.keys());
}

#[then("the mistake stays in it beside its correction")]
fn mistake_and_correction(world: &mut TypingWorld) {
    let mut presses = recorded_keys(world);
    presses.retain(|key| key["kind"] == "press");
    let mistake = &presses[3];
    let correction = &presses[5];

    assert_ne!(mistake["typed"], mistake["expected"]);
    assert_eq!(presses[4]["typed"], "Backspace");
    assert_eq!(correction["typed"], correction["expected"]);
    assert_eq!(correction["correction"], json!(true));
    for place in ["word", "position"] {
        assert_eq!(mistake[place], correction[place]);
    }
}

#[then("the journal still holds the first test unchanged, followed by the second")]
fn first_then_second(world: &mut TypingWorld) {
    assert_ne!(world.journal_before, b"");
    assert!(journal_bytes(world).starts_with(&world.journal_before));
    assert_ne!(world.first_test.0, world.id);
    assert_eq!(recorded_keys(world), world.typist.keys());
}

#[then("the journal holds every key of the test once")]
fn every_key_once(world: &mut TypingWorld) {
    assert_eq!(recorded_keys(world), world.typist.keys());
    let types: Vec<Value> = lines(world)
        .into_iter()
        .map(|line| line["type"].clone())
        .filter(|kind| kind != "key")
        .collect();
    assert_eq!(types, ["test_started", "test_finished"]);
}

#[then("the trainer still knows the results of both tests")]
async fn both_results(world: &mut TypingWorld) {
    let second = (world.id.clone(), world.results.clone());
    for (id, results) in [world.first_test.clone(), second] {
        let path = format!("/api/tests/{id}/results");
        let (status, answer) = call(world, Method::GET, &path, &Value::Null).await;
        assert_eq!((status, answer), (StatusCode::OK, results));
    }
}

#[then("every whole line stays readable")]
fn whole_lines(world: &mut TypingWorld) {
    first_then_second(world);
    let bytes = journal_bytes(world);
    let all = bytes.split(|byte| *byte == b'\n');
    let broken: Vec<&[u8]> = all
        .filter(|line| serde_json::from_slice::<Value>(line).is_err())
        .collect();
    assert_eq!(broken, [CUT_LINE.as_bytes(), b""]);
}

#[then("the start fails and names the folder and the setting")]
fn start_fails(world: &mut TypingWorld) {
    let folder = journal_folder(world).display().to_string();
    let Some(Err(error @ StartTypingError::Journal(_))) = &world.started else {
        panic!("the trainer started: {:?}", world.started);
    };
    let text = error.to_string();
    assert!(
        text.contains(&folder) && text.contains("journal_folder"),
        "{text}"
    );
}
