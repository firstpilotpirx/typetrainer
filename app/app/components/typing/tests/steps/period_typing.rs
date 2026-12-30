//! Tests typed on the days of a period.

use cucumber::given;

use super::typed_text::{GAP_MS, finish_on, open_trainer, show_text};
use super::typing_test::{end_test_at, morning};
use crate::TypingWorld;

/// The day the scenarios run on.
pub(super) const TODAY: &str = "2026-06-30";
const YESTERDAY: &str = "2026-06-29";
const MINUTE: u32 = 60;
const MINUTE_MS: u32 = 60_000;
/// With its space a word of 5 letters, as the speed counts them.
const WORD: &str = "that";
const LETTERS: u32 = 5;
/// The time of a letter at 40 words per minute.
pub(super) const LETTER_MS: u32 = 300;

/// Types a test of that number at an even speed in words per minute.
async fn type_at(world: &mut TypingWorld, number: u32, started_at: &str, seconds: u32, speed: u32) {
    open_trainer(world).await;
    let words = speed * seconds / MINUTE;
    let typed = show_text(world, number, &[(WORD, WORD, words.try_into().unwrap())]);
    let gap_ms = MINUTE_MS / (speed * LETTERS);
    world.typist.write(&format!("{typed} "), gap_ms);
    end_test_at(world, seconds, started_at).await;
}

pub(super) async fn type_on(world: &mut TypingWorld, number: u32, day: &str, speed: u32) {
    type_at(world, number, &morning(day), MINUTE, speed).await;
}

async fn type_on_days(world: &mut TypingWorld, days: &[&str]) {
    for (day, number) in days.iter().zip(1..) {
        type_on(world, number, day, 40).await;
    }
}

#[given("today is Tuesday, 30 June 2026")]
fn today_is_known(world: &mut TypingWorld) {
    assert_eq!(world.storage.today.0.to_string(), TODAY);
}

#[given("the user typed nothing today")]
async fn nothing_today(world: &mut TypingWorld) {
    type_on_days(world, &[YESTERDAY]).await;
}

#[given("tests were typed today, 6 days ago and 7 days ago")]
async fn around_a_week(world: &mut TypingWorld) {
    type_on_days(world, &[TODAY, "2026-06-24", "2026-06-23"]).await;
}

#[given("a test began at 23:59 yesterday and ended today")]
async fn before_midnight(world: &mut TypingWorld) {
    type_at(world, 1, "2026-06-29T23:59:30+01:00", MINUTE, 40).await;
}

#[given(expr = "the user typed tests at {int} words per minute and practice at {int}")]
async fn both_kinds(world: &mut TypingWorld, tests: u32, practice: u32) {
    type_on(world, 1, TODAY, tests).await;
    practise(world, 2, practice).await;
}

async fn practise(world: &mut TypingWorld, number: u32, speed: u32) {
    world.practice.choose("words".parse().unwrap());
    type_on(world, number, TODAY, speed).await;
    world.practice.choice = serde_json::Value::Null;
}

#[given(expr = "the user typed {int} tests and {int} practices today")]
async fn some_of_both(world: &mut TypingWorld, tests: u32, practices: u32) {
    for number in 0..tests {
        type_on(world, number, TODAY, 40).await;
    }
    for number in tests..tests + practices {
        practise(world, number, 20).await;
    }
}

#[given(
    expr = "a test of {int} minute at {int} words per minute and one of {int} minutes at {int}"
)]
async fn long_and_short(world: &mut TypingWorld, short: u32, fast: u32, long: u32, slow: u32) {
    type_at(world, 1, &morning(TODAY), short * MINUTE, fast).await;
    type_at(world, 2, &morning(TODAY), long * MINUTE, slow).await;
}

#[given(expr = "the speed was {int} in the 30 days before and is {int} in the last 30 days")]
async fn two_months(world: &mut TypingWorld, before: u32, now: u32) {
    type_on(world, 1, "2026-05-31", before).await;
    type_on(world, 2, "2026-06-01", now).await;
}

#[given("the user began to type this week")]
async fn began_this_week(world: &mut TypingWorld) {
    type_on_days(world, &["2026-06-28", TODAY]).await;
}

#[given("the user typed on Monday and Wednesday only")]
async fn two_days(world: &mut TypingWorld) {
    type_on_days(world, &["2026-06-24", YESTERDAY]).await;
}

#[given(expr = "the user has typed for {int} days")]
async fn some_days(world: &mut TypingWorld, days: u32) {
    for number in 1..=days {
        type_on(world, number, &format!("2026-06-{:02}", 20 + number), 40).await;
    }
}

#[given("in the period \"r\" was right in 88 of 100 cases and took 300 milliseconds on average")]
async fn known_r(world: &mut TypingWorld) {
    open_trainer(world).await;
    let parts = [("ar", "ar", 88), ("ar", "ax", 12)];
    finish_on(world, 1, TODAY, LETTER_MS, &parts).await;
}

#[given("the user typed \"q\" 3 times in the period")]
async fn few_q(world: &mut TypingWorld) {
    open_trainer(world).await;
    let parts = [("q", "q", 3), ("e", "e", 10)];
    finish_on(world, 1, TODAY, GAP_MS, &parts).await;
}

#[given("no word was typed twice in the period")]
async fn every_word_once(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_on(
        world,
        1,
        TODAY,
        GAP_MS,
        &[("their about", "their about", 1)],
    )
    .await;
}
