use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::word_list::{made_up, start_in_memory};
use crate::TypingWorld;
use crate::support::{call_json::call_json, typist::WORDS_IN_LINE};

/// The day of a test when it does not matter.
pub(super) const DAY: &str = "2026-01-31";
/// Enough words for a test of 60 seconds.
const WORDS: usize = 400;
const SECONDS: u32 = 60;
const SECOND_MS: u32 = 1_000;
const STEP_MS: u32 = 250;
const LINES: usize = 2;
const LETTERS_OF_A_WORD: f64 = 5.0;

pub(super) async fn call(
    world: &TypingWorld,
    method: Method,
    path: &str,
    body: &Value,
) -> (StatusCode, Value) {
    let Some(Ok(router)) = &world.started else {
        panic!("the trainer did not start: {:?}", world.started);
    };
    call_json(router, method, path, body.to_string()).await
}

#[given(expr = "a test of {int} seconds")]
async fn new_test(world: &mut TypingWorld, seconds: u32) {
    world.list = made_up(WORDS);
    start_in_memory(world).await;
    begin_seconds(world, seconds).await;
}

/// Shows the user a new test of 60 seconds.
pub(super) async fn begin_test(world: &mut TypingWorld) {
    begin_seconds(world, SECONDS).await;
}

async fn begin_seconds(world: &mut TypingWorld, seconds: u32) {
    begin(world, "/api/tests", &json!({ "seconds": seconds })).await;
}

/// Shows the user the new test a call gives.
pub(super) async fn begin(world: &mut TypingWorld, path: &str, wish: &Value) {
    let (status, test) = call(world, Method::POST, path, wish).await;
    assert_eq!(status, StatusCode::OK, "{test}");
    world.id = test["id"].as_str().unwrap().to_owned();
    world.test = serde_json::from_value(test["words"].clone()).unwrap();
    world.typist.face(&world.test);
    world.practice.trained = serde_json::from_value(test["trained"].clone()).unwrap_or_default();
}

/// Sends the keys typed so far.
pub(super) async fn send_keys(world: &mut TypingWorld) {
    send_keys_of(world, SECONDS, &morning(DAY)).await;
}

/// The time a test begins when only its day matters.
pub(super) fn morning(day: &str) -> String {
    format!("{day}T09:30:00+01:00")
}

/// Sends the keys typed so far in a test of that length and start.
pub(super) async fn send_keys_of(world: &mut TypingWorld, seconds: u32, started_at: &str) {
    let mut body = json!({
        "start": {
            "seconds": seconds,
            "words": world.test,
            "started_at": started_at,
        },
        "keys": world.typist.keys(),
    });
    if !world.practice.choice.is_null() {
        body["start"]["practice"] = world.practice.shown();
    }
    if let Some(steps) = world.practice.ladder.steps() {
        body["start"]["steps"] = steps;
    }
    let path = format!("/api/tests/{}/keys", world.id);
    let (status, answer) = call(world, Method::POST, &path, &body).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{answer}");
}

/// Sends the keys typed so far, ends the test after its whole time and keeps the results.
pub(super) async fn end_test(world: &mut TypingWorld) {
    end_test_of(world, SECONDS, DAY).await;
}

pub(super) async fn end_test_of(world: &mut TypingWorld, seconds: u32, day: &str) {
    end_test_at(world, seconds, &morning(day)).await;
}

/// The same for a test that began at that time.
pub(super) async fn end_test_at(world: &mut TypingWorld, seconds: u32, started_at: &str) {
    send_keys_of(world, seconds, started_at).await;
    let end = json!({ "ended": "time", "elapsed_ms": seconds * SECOND_MS });
    let path = format!("/api/tests/{}/finish", world.id);
    let (status, results) = call(world, Method::POST, &path, &end).await;
    assert_eq!(status, StatusCode::OK, "{results}");
    world.results = results;
}

#[given(expr = "the user pressed {int} right letters and {int} wrong one")]
async fn pressed(world: &mut TypingWorld, right: u32, wrong: u32) {
    new_test(world, SECONDS).await;
    type_letters(world, right, wrong);
}

fn type_letters(world: &mut TypingWorld, right: u32, wrong: u32) {
    for number in 0..right + wrong {
        world.typist.letter(number * STEP_MS, number < right);
    }
}

#[given(expr = "the user typed {int} letters in every second")]
async fn typed_evenly(world: &mut TypingWorld, letters: u32) {
    new_test(world, SECONDS).await;
    for second in 0..SECONDS {
        for letter in 0..letters {
            let at_ms = second * SECOND_MS + letter * STEP_MS;
            world.typist.letter(at_ms, true);
        }
    }
}

#[when(expr = "the user ends it with {int} right letters and {int} wrong ones in the text")]
async fn ends_with(world: &mut TypingWorld, right: u32, wrong: u32) {
    type_letters(world, right, wrong);
    end_test(world).await;
}

#[when(expr = "the user corrects the wrong one with {int} right press and the test ends")]
async fn corrects(world: &mut TypingWorld, presses: u32) {
    world.typist.backspace(10 * SECOND_MS);
    for press in 0..presses {
        world.typist.letter((11 + press) * SECOND_MS, true);
    }
    end_test(world).await;
}

#[when("the test ends")]
async fn ends(world: &mut TypingWorld) {
    end_test(world).await;
}

#[given("Enter at the end of a line is on")]
fn enter_is_on(world: &mut TypingWorld) {
    world.typist.enter_at_line_end = true;
}

#[when("the user types two lines without a mistake and the test ends")]
async fn types_two_lines(world: &mut TypingWorld) {
    new_test(world, SECONDS).await;
    world.typist.lines(LINES, STEP_MS);
    end_test(world).await;
}

#[then("the speed counts Enter like a space")]
fn enter_counts_like_a_space(world: &mut TypingWorld) {
    let words = &world.test[..LINES * WORDS_IN_LINE];
    let letters: usize = words.iter().map(|word| word.len() + 1).sum();
    let letters = u32::try_from(letters).unwrap();
    assert_near(
        figure(world, "speed"),
        f64::from(letters) / LETTERS_OF_A_WORD,
    );
}

#[then(expr = "the accuracy is {int} percent")]
fn accuracy_in_percent(world: &mut TypingWorld, percent: u32) {
    assert_near(figure(world, "accuracy"), f64::from(percent));
}

fn figure(world: &TypingWorld, name: &str) -> f64 {
    world.results[name].as_f64().unwrap()
}

fn assert_near(figure: f64, wanted: f64) {
    assert!((figure - wanted).abs() < 0.001, "{figure}, not {wanted}");
}

#[then(expr = "the speed is {int} words per minute")]
fn speed_is(world: &mut TypingWorld, speed: u32) {
    assert_near(figure(world, "speed"), f64::from(speed));
}

#[then(expr = "the accuracy is {int} of {int} presses")]
fn accuracy_is(world: &mut TypingWorld, right: u32, all: u32) {
    let wanted = 100.0 * f64::from(right) / f64::from(all);
    assert_near(figure(world, "accuracy"), wanted);
}

#[then(expr = "the consistency is {int} percent")]
fn consistency_is(world: &mut TypingWorld, percent: u32) {
    assert_near(figure(world, "consistency"), f64::from(percent));
}
