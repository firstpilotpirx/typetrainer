use std::fs::{OpenOptions, Permissions};
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};
use typing::StartTypingError;

use super::ladder::ladder_typing::send_ladder_keys;
use super::practice::begin_practice;
use super::practice_by_mistakes::mistype_r_and_b;
use super::typed_text::{finish_text, names};
use super::typing_test::{begin_test, call, end_test, send_keys};
use super::word_list::start_trainer;
use crate::support::typist::{ENTER, WORDS_IN_LINE};
use crate::{TypingWorld, journal_folder};

const CUT_LINE: &str = r#"{"type":"key","v":1,"te"#;
const STEP_MS: u32 = 250;
pub(super) const OLD_TEST: &str = "000000000000000000000000000000aa";
/// The made-up test of version 0.2.0: a press of `t` in every second, the third one wrong.
const OLD_PRESSES: u32 = 60;
const OLD_WRONG: u32 = 2;
const OLD_STEP_MS: u32 = 1_000;
/// Enough lines to judge a symbol.
const MANY_WORDS: usize = 40;

pub(super) fn journal_file(world: &mut TypingWorld) -> PathBuf {
    journal_folder(world).join("journal.jsonl")
}

fn journal_bytes(world: &mut TypingWorld) -> Vec<u8> {
    std::fs::read(journal_file(world)).unwrap_or_default()
}

/// Every line that can be read, the oldest first.
pub(super) fn lines(world: &mut TypingWorld) -> Vec<Value> {
    let bytes = journal_bytes(world);
    let lines = bytes.split(|byte| *byte == b'\n');
    lines
        .filter_map(|line| serde_json::from_slice(line).ok())
        .collect()
}

/// The recorded keys of the present test, as the page sent them.
pub(super) fn recorded_keys(world: &mut TypingWorld) -> Vec<Value> {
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

/// The lines version 0.2.0 wrote for a made-up test.
fn old_lines() -> String {
    let word = "t".repeat(60);
    let start = format!(
        r#"{{"type":"test_started","v":1,"test":"{OLD_TEST}","mode":"normal","seconds":60,"started_at":"2026-01-31T09:30:00+01:00","words":["{word}"]}}"#
    );
    let end = format!(
        r#"{{"type":"test_finished","v":1,"test":"{OLD_TEST}","ended":"time","elapsed_ms":60000}}"#
    );
    let mut lines = vec![start];
    lines.extend((0..OLD_PRESSES).map(old_press));
    lines.extend([end, String::new()]);
    lines.join("\n")
}

fn old_press(seq: u32) -> String {
    let at_ms = seq * OLD_STEP_MS;
    let typed = if seq == OLD_WRONG { 'r' } else { 't' };
    format!(
        r#"{{"type":"key","v":1,"test":"{OLD_TEST}","seq":{seq},"kind":"press","at_ms":{at_ms},"expected":"t","typed":"{typed}","word":0,"position":{seq},"correction":false}}"#
    )
}

#[given("a journal with a finished test of the version before practice")]
fn old_journal(world: &mut TypingWorld) {
    std::fs::create_dir(journal_folder(world)).unwrap();
    std::fs::write(journal_file(world), old_lines()).unwrap();
}

#[when("the trainer starts and the results of that test are asked for")]
async fn ask_for_old_results(world: &mut TypingWorld) {
    start_trainer(world).await;
    let path = format!("/api/tests/{OLD_TEST}/results");
    let (status, results) = call(world, Method::GET, &path, &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{results}");
    world.results = results;
}

#[then("the results are the same as before")]
fn old_results(world: &mut TypingWorld) {
    let points: Vec<Value> = (1..=12)
        .map(|part| json!({ "second": part * 5, "speed": if part == 1 { 9.6 } else { 12.0 } }))
        .collect();
    let before = json!({
        "speed": 11.8, "accuracy": 98.333, "consistency": 100.0, "speed_by_time": points,
    });
    assert_eq!(world.results, before);
}

/// Shows a new practice, unless one by mistakes or a lesson is shown already.
#[when("the user types in it")]
async fn types_practice(world: &mut TypingWorld) {
    if !world.practice.ladder.lines.is_empty() {
        type_right(world, 0..4);
        send_ladder_keys(world).await;
        return;
    }
    if world.practice.trained.is_empty() {
        start_trainer(world).await;
        begin_practice(world).await;
    }
    type_right(world, 0..4);
    send_keys(world).await;
}

/// What the journal says was trained in the present test.
fn recorded_practice(world: &mut TypingWorld) -> Value {
    let mut begun = lines(world);
    begun.retain(|line| line["type"] == "test_started" && line["test"] == world.id.as_str());

    assert_eq!(begun.len(), 1);
    assert_eq!(begun[0]["mode"], "practice");
    begun[0]["practice"].take()
}

#[then("the journal names that test practice of the letters \"r\" and \"b\"")]
fn names_practice(world: &mut TypingWorld) {
    let practice =
        json!({ "what": "letters", "group": "all", "chosen": ["r", "b"], "capitals": false });
    assert_eq!(recorded_practice(world), practice);
}

/// Practice by mistakes after a test in which "r" and "b" were the worst letters.
#[given("the trainer picked \"r\" and \"b\" for practice of letters by mistakes")]
async fn picked(world: &mut TypingWorld) {
    start_trainer(world).await;
    mistype_r_and_b(world).await;
    world
        .practice
        .choose("letters by mistakes".parse().unwrap());
    begin_practice(world).await;
    assert_eq!(world.practice.trained, ["r", "b"]);
}

#[given("practice by mistakes of \"r\" and \"b\" is shown and the trainer is started again")]
async fn picked_before_a_restart(world: &mut TypingWorld) {
    picked(world).await;
    start_trainer(world).await;
}

#[then("the journal names that test practice by mistakes of the letters \"r\" and \"b\"")]
#[then("the journal still names \"r\" and \"b\" as trained")]
fn names_mistakes(world: &mut TypingWorld) {
    let practice = json!({
        "what": "letters", "group": "all", "chosen": ["r", "b"], "capitals": false,
        "by": "mistakes",
    });
    assert_eq!(recorded_practice(world), practice);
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

#[when("the user types a line and presses Enter")]
async fn types_a_line(world: &mut TypingWorld) {
    start_trainer(world).await;
    begin_test(world).await;
    world.typist.lines(1, STEP_MS);
    send_keys(world).await;
}

#[then("the journal holds Enter as expected and as typed at the end of that line")]
fn recorded_enter(world: &mut TypingWorld) {
    let mut presses = recorded_keys(world);
    presses.retain(|key| key["kind"] == "press");
    let place = |key: &Value| json!([key["expected"], key["typed"], key["word"], key["position"]]);
    let last_word = WORDS_IN_LINE - 1;
    let after_it = world.test[last_word].chars().count();

    let enter = json!([ENTER, ENTER, last_word, after_it]);
    assert_eq!(presses.last().map(place), Some(enter));
}

#[given("the user often pressed the space bar where Enter was needed")]
async fn space_for_enter(world: &mut TypingWorld) {
    world.typist.enter_at_line_end = true;
    start_trainer(world).await;
    finish_text(world, 1, &[("the", "the", MANY_WORDS)]).await;
}

#[then("Enter typed as a space is among the mixed up letters")]
fn enter_is_mixed_up(world: &mut TypingWorld) {
    let ends_typed = MANY_WORDS / WORDS_IN_LINE - 1;
    let pair = json!([{ "expected": ENTER, "typed": " ", "times": ends_typed }]);
    assert_eq!(world.results["mixed_up"], pair);
}

#[then("Enter is not among the numbers and symbols")]
fn enter_is_no_symbol(world: &mut TypingWorld) {
    assert_eq!(names(&world.results["symbols"]), Vec::<&str>::new());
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
