//! The lines of a lesson and its end.

use std::collections::BTreeSet;

use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::ladder_typing::{
    Typed, begin_lesson, end_ladder, get_line, lesson_of, mix_of, reach, type_letters, type_line,
};
use crate::TypingWorld;
use crate::steps::typing_test::call;

/// The letters of the home row in the order of the alphabet.
const HOME_ROW: &str = "adfghjkls";
const LETTERS_OF_THE_ROW: usize = 9;
const WORDS_OF_A_LESSON: usize = 6;
const LONG: usize = 8;
/// A word of today and terms of IT and engineering.
const TERMS: [&str; 3] = ["internet", "compiler", "torque"];
/// Enough lines to see what chance does.
const MANY_LINES: usize = 3;

/// What a line trains and its step, to compare with the words of a scenario.
fn owned((name, reached): (&str, &str)) -> (String, String) {
    (name.to_owned(), reached.to_owned())
}

#[given(expr = "the user typed the first line of the lesson of {string} well")]
async fn first_line(world: &mut TypingWorld, name: String) {
    begin_lesson(world, &lesson_of(&[name.as_str()])).await;
    type_letters(world, Typed::Well);
}

#[given(expr = "the user types a line of the step {string} in the lesson of {string}")]
#[given(expr = "the user is at the step {string} of the lesson of {string}")]
async fn at_the_step(world: &mut TypingWorld, reached: String, name: String) {
    begin_lesson(world, &lesson_of(&[name.as_str()])).await;
    reach(world, name.as_str(), reached.as_str()).await;
    assert!(!world.practice.ladder.over);
}

#[given("the user started the mix of the home row")]
async fn mix_of_the_row(world: &mut TypingWorld) {
    begin_lesson(world, &mix_of("letters", "home-row")).await;
}

#[given("the user typed a line of every letter of the home row but \"a\" well in its mix")]
async fn all_but_a(world: &mut TypingWorld) {
    mix_of_the_row(world).await;
    for _ in 0..LETTERS_OF_THE_ROW {
        let ladder = &world.practice.ladder;
        let is_a = ladder.line(ladder.now()).0 == "a";
        let how = if is_a { Typed::Fairly } else { Typed::Well };
        type_line(world, how).await;
    }
    assert!(!world.practice.ladder.over);
}

#[given("the user started the lesson of long words")]
async fn long_words(world: &mut TypingWorld) {
    begin_lesson(world, &mix_of("words", "long")).await;
}

#[given(expr = "the user types the lessons of {string} and {string} together and \"r\" has passed")]
async fn r_has_passed(world: &mut TypingWorld, first: String, second: String) {
    begin_lesson(world, &lesson_of(&[first.as_str(), second.as_str()])).await;
    loop {
        let ladder = &world.practice.ladder;
        let (name, reached) = ladder.line(ladder.now());
        let (is_r, last) = (name == "r", (name, reached) == ("r", "mixed"));
        type_line(world, if is_r { Typed::Well } else { Typed::Badly }).await;
        if last {
            break;
        }
    }
}

#[when(expr = "the user starts the lesson of {string}")]
async fn starts(world: &mut TypingWorld, name: String) {
    begin_lesson(world, &lesson_of(&[name.as_str()])).await;
}

#[when(expr = "the user starts the lessons of {string} and {string} together")]
async fn starts_two(world: &mut TypingWorld, first: String, second: String) {
    begin_lesson(world, &lesson_of(&[first.as_str(), second.as_str()])).await;
}

#[when("the user starts a lesson of the words \"internet\", \"compiler\" and \"torque\"")]
async fn starts_terms(world: &mut TypingWorld) {
    begin_lesson(world, &lesson_of(&TERMS)).await;
}

#[when("the user types the line well to its end")]
async fn types_to_its_end(world: &mut TypingWorld) {
    type_line(world, Typed::Well).await;
}

#[when("the user types the line of \"a\" well")]
async fn types_a(world: &mut TypingWorld) {
    let ladder = &world.practice.ladder;
    assert_eq!(ladder.line(ladder.now()), ("a", "mixed"));
    type_line(world, Typed::Well).await;
}

#[when("the user stops the lesson")]
async fn stops(world: &mut TypingWorld) {
    let path = format!("/api/tests/{}/finish", world.id);
    let end = json!({ "ended": "stopped", "elapsed_ms": 600_000 });
    let (status, results) = call(world, Method::POST, &path, &end).await;
    assert_eq!(status, StatusCode::OK, "{results}");
    world.results = results;
}

#[when("the user types a line of every letter of it")]
async fn types_the_row(world: &mut TypingWorld) {
    for _ in 1..world.practice.ladder.names().len() {
        type_line(world, Typed::Well).await;
    }
}

#[when("the user types a line of each of its words")]
async fn types_every_word(world: &mut TypingWorld) {
    for _ in 0..WORDS_OF_A_LESSON - 1 {
        type_line(world, Typed::Perfectly).await;
    }
}

#[when("lines of the step \"words\" of the lesson of \"b\" are made")]
async fn with_capitals(world: &mut TypingWorld) {
    let mut wish = lesson_of(&["b"]);
    wish["capitals"] = json!(world.practice.capitals);
    begin_lesson(world, &wish).await;
    reach(world, "b", "words").await;
    for _ in 0..MANY_LINES {
        type_line(world, Typed::Fairly).await;
    }
}

#[then(
    expr = "the first line holds groups of {string} and another letter and is of the step {string}"
)]
fn first_groups(world: &mut TypingWorld, name: String, reached: String) {
    let ladder = &world.practice.ladder;
    let words = ladder.words(0);
    let mut letters: Vec<char> = words.concat().chars().collect();
    letters.sort_unstable();
    letters.dedup();
    assert_eq!(letters.len(), 2, "{words:?}");
    assert!(words.iter().all(|group| group.contains(name.as_str())));
    assert_eq!(owned(ladder.line(0)), (name, reached));
}

#[then(expr = "the last line is of the step {string} of {string}")]
fn last_line_is(world: &mut TypingWorld, reached: String, name: String) {
    let ladder = &world.practice.ladder;
    assert_eq!(owned(ladder.last_line()), (name, reached));
}

fn only_trained(world: &TypingWorld) -> &Value {
    let trained = world.results["trained"].as_array().unwrap();
    assert_eq!(trained.len(), 1);
    &trained[0]
}

#[then(expr = "the lesson is over and its results show {string} as passed")]
async fn over_and_passed(world: &mut TypingWorld, name: String) {
    assert!(world.practice.ladder.over);
    get_line(world).await;
    assert!(world.practice.ladder.over);
    end_ladder(world).await;
    let trained = only_trained(world);
    assert_eq!(
        (&trained["name"], &trained["passed"]),
        (&json!(name), &json!(true))
    );
}

#[then(expr = "its results show {string} as stopped at {string}")]
fn stopped_at(world: &mut TypingWorld, name: String, reached: String) {
    let trained = only_trained(world);
    assert_eq!(
        (&trained["name"], &trained["step"], &trained["passed"]),
        (&Value::from(name), &Value::from(reached), &json!(false))
    );
}

#[then(expr = "each line trains another letter of the home row at the step {string}")]
fn every_letter_once(world: &mut TypingWorld, reached: String) {
    let ladder = &world.practice.ladder;
    let lines: BTreeSet<(String, String)> = (0..LETTERS_OF_THE_ROW)
        .map(|at| owned(ladder.line(at)))
        .collect();
    let (letters, reached_steps): (String, BTreeSet<String>) = lines.into_iter().unzip();
    assert_eq!(letters, HOME_ROW);
    assert_eq!(reached_steps, BTreeSet::from([reached]));
}

#[then("its words hold letters of the home row only, where the list has such words")]
fn of_the_row(world: &mut TypingWorld) {
    let of_row = |word: &String| word.chars().all(|letter| HOME_ROW.contains(letter));
    let ladder = &world.practice.ladder;
    let mut pure = 0;
    for at in 0..LETTERS_OF_THE_ROW {
        let (name, _) = ladder.line(at);
        let mut listed = world.list.iter();
        if listed.any(|word| of_row(word) && word.contains(name)) {
            let words = ladder.words(at);
            assert!(words.iter().all(of_row), "{words:?}");
            pure += 1;
        }
    }
    assert!(pure >= LETTERS_OF_THE_ROW - 1, "{pure}");
}

#[then("every word of the lesson has 8 letters or more")]
fn only_long(world: &mut TypingWorld) {
    assert!(world.test.iter().all(|word| word.chars().count() >= LONG));
}

#[then("every third word of a line is the trained one")]
fn every_third(world: &mut TypingWorld) {
    let ladder = &world.practice.ladder;
    let mut trained = Vec::new();
    for at in 0..WORDS_OF_A_LESSON {
        let (name, reached) = ladder.line(at);
        assert_eq!(reached, "mixed");
        for (place, word) in ladder.words(at).iter().enumerate() {
            assert_eq!(word == name, place % 3 == 0, "{name}");
        }
        trained.push(name);
    }
    trained.sort_unstable();
    trained.dedup();
    assert_eq!(trained.len(), WORDS_OF_A_LESSON);
}

#[then(
    expr = "the first line trains {string} and the second one {string}, both at the step {string}"
)]
fn first_two(world: &mut TypingWorld, first: String, second: String, reached: String) {
    let ladder = &world.practice.ladder;
    let lines = [0, 1].map(|at| owned(ladder.line(at)));
    assert_eq!(lines, [(first, reached.clone()), (second, reached)]);
}

#[then(expr = "the lesson of {string} is shown")]
fn is_shown(world: &mut TypingWorld, name: String) {
    let ladder = &world.practice.ladder;
    assert_eq!(ladder.names().len(), 1);
    assert_eq!(owned(ladder.line(0)), (name, "keys".to_owned()));
}

#[then("the lesson trains these three words")]
fn trains_terms(world: &mut TypingWorld) {
    let ladder = &world.practice.ladder;
    assert_eq!(ladder.names(), TERMS);
    let lines: Vec<&str> = (0..TERMS.len()).map(|at| ladder.line(at).0).collect();
    assert_eq!(lines, TERMS);
}

fn is_capital(word: &str) -> bool {
    word.starts_with(|first: char| first.is_uppercase())
}

#[then("some of their words begin with a capital letter")]
fn some_capitals(world: &mut TypingWorld) {
    let words = world.practice.ladder.typed_of("words").concat();
    assert!(words.iter().any(|word| is_capital(word)), "{words:?}");
    assert!(words.iter().any(|word| !is_capital(word)), "{words:?}");
}

#[then("the other words and the line of the first step hold small letters only")]
fn rest_is_small(world: &mut TypingWorld) {
    let ladder = &world.practice.ladder;
    for word in ladder.typed_of("words").concat() {
        let rest = &word[usize::from(is_capital(&word))..];
        assert!(!rest.contains(char::is_uppercase), "{word}");
    }
    let keys = ladder.typed_of("keys").concat().concat();
    assert!(!keys.is_empty() && !keys.contains(char::is_uppercase));
}
