//! Starts practice of mistakes and types its lines.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::TypingWorld;
use crate::steps::typed_text::{GAP_MS, SECONDS, open_trainer};
use crate::steps::typing_test::{DAY, call, end_test_of, morning, send_keys_of};

pub(super) const MISTAKE_PRACTICE: &str = "/api/mistake-practice";
pub(super) const LESSONS: &str = "/api/lessons";
/// The length of a lesson.
pub(super) const LESSON_SECONDS: u32 = 3_600;
/// Wrong letters stand so far apart, the first of them at this place.
const APART: usize = 5;
const FIRST_WRONG: usize = 2;
const LONGEST_LINE: usize = 44;
const LONGEST_COMBINATION: usize = 3;

/// How well a line is typed.
#[derive(Debug, Clone, Copy)]
pub(in crate::steps) enum Typed {
    Perfectly,
    Well,
    Fairly,
    Badly,
}

impl Typed {
    /// The way that gives about so many percent.
    pub(super) fn of_percent(percent: u32) -> Self {
        match percent {
            96.. => Self::Well,
            90..96 => Self::Fairly,
            _ => Self::Badly,
        }
    }

    fn wrong_letters(self) -> usize {
        match self {
            Self::Perfectly => 0,
            Self::Well => 1,
            Self::Fairly => 3,
            Self::Badly => 6,
        }
    }

    fn holds(self, share: u64) -> bool {
        match self {
            Self::Perfectly => share == 100_000,
            Self::Well => share >= 96_000,
            Self::Fairly => (90_000..96_000).contains(&share),
            Self::Badly => share < 90_000,
        }
    }
}

/// The kind of an item in the calls.
pub(super) fn kind_of(name: &str) -> &'static str {
    match name.chars().next() {
        Some(digit) if digit.is_ascii_digit() => "numbers",
        Some(symbol) if symbol.is_ascii_punctuation() => "symbols",
        _ if name.len() == 1 => "letters",
        _ if name.len() <= LONGEST_COMBINATION => "combinations",
        _ => "words",
    }
}

/// The wish for practice of these mistakes, as the report sends it.
pub(in crate::steps) fn named_spots(names: &[&str]) -> Value {
    let spots = names
        .iter()
        .map(|name| json!({ "what": kind_of(name), "name": name }));
    json!({ "spots": spots.collect::<Vec<_>>() })
}

/// The wish with the layout the user picked, as the page sends it.
fn name_layout(world: &TypingWorld, wish: &mut Value) {
    if let Some(layout) = &world.practice.layout {
        wish["layout"] = json!(layout);
    }
}

async fn ask(world: &TypingWorld, wish: &Value) -> (StatusCode, Value) {
    let mut wish = wish.clone();
    wish["seconds"] = json!(SECONDS);
    name_layout(world, &mut wish);
    call(world, Method::POST, MISTAKE_PRACTICE, &wish).await
}

/// What the trainer answers to the wish of the scenario when it does not start.
pub(super) async fn ladder_refusal(world: &TypingWorld) -> (StatusCode, Value) {
    ask(world, &world.practice.ladder.wish).await
}

/// Shows the user a new practice.
pub(in crate::steps) async fn begin_ladder(world: &mut TypingWorld, wish: Value) {
    let (status, practice) = ask(world, &wish).await;
    assert_eq!(status, StatusCode::OK, "{practice}");
    assert_eq!(practice["seconds"], json!(SECONDS));
    show(world, &practice);
    world.practice.ladder.wish = wish;
}

/// The wish for the lessons of these items together.
pub(in crate::steps) fn lesson_of(items: &[&str]) -> Value {
    json!({ "what": kind_of(items[0]), "items": items })
}

/// The wish for a mix.
pub(super) fn mix_of(what: &str, group: &str) -> Value {
    json!({ "what": what, "mix": group })
}

/// Shows the user a new lesson.
pub(in crate::steps) async fn begin_lesson(world: &mut TypingWorld, wish: &Value) {
    open_trainer(world).await;
    let mut wish = wish.clone();
    name_layout(world, &mut wish);
    let (status, lesson) = call(world, Method::POST, LESSONS, &wish).await;
    assert_eq!(status, StatusCode::OK, "{lesson}");
    assert_eq!(lesson["seconds"], json!(LESSON_SECONDS));
    show(world, &lesson);
    world.practice.ladder.lesson = lesson["lesson"].clone();
}

fn show(world: &mut TypingWorld, practice: &Value) {
    world.id = practice["id"].as_str().unwrap().to_owned();
    let ladder = &mut world.practice.ladder;
    ladder.leave();
    ladder.spots = serde_json::from_value(practice["spots"].clone()).unwrap();
    ladder.lines = serde_json::from_value(practice["lines"].clone()).unwrap();
    ladder.layout = practice["layout"].clone();
    world.test = (0..ladder.lines.len())
        .flat_map(|at| ladder.words(at))
        .collect();
    world.typist.face(&world.test);
}

/// The text of the present line with its end.
pub(super) fn line_text(world: &TypingWorld) -> String {
    let ladder = &world.practice.ladder;
    let text = ladder.words(ladder.now()).join(" ") + " ";
    assert!(text.chars().count() <= LONGEST_LINE, "{text}");
    text
}

/// Types the present line to its end.
pub(super) fn type_letters(world: &mut TypingWorld, how: Typed) {
    let wrong = how.wrong_letters();
    let is_wrong = |at: usize| at % APART == FIRST_WRONG && at / APART < wrong;
    let text = line_text(world);
    let typed = text.chars().enumerate();
    let typed: String = typed
        .map(|(at, letter)| if is_wrong(at) { '#' } else { letter })
        .collect();
    world.typist.write(&typed, GAP_MS);
}

/// Sends the keys and gets the next line, as the page does when a line ends.
pub(super) async fn get_line(world: &mut TypingWorld) {
    send_ladder_keys(world).await;
    let path = format!("/api/tests/{}/lines", world.id);
    let have = json!({ "have": world.practice.ladder.lines.len() });
    let (status, answer) = call(world, Method::POST, &path, &have).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let ladder = &mut world.practice.ladder;
    ladder.shares.push(answer["last_right"].as_u64().unwrap());
    if answer.get("done") == Some(&json!(true)) {
        ladder.over = true;
        assert_eq!(Some(&answer["line"]), ladder.lines.last());
        return;
    }
    assert_eq!(answer.get("done"), None);
    ladder.lines.push(answer["line"].clone());
    let words = ladder.words(ladder.lines.len() - 1);
    world.typist.grow(&words);
    world.test.extend(words);
}

fn seconds(world: &TypingWorld) -> u32 {
    if world.practice.ladder.lesson.is_null() {
        SECONDS
    } else {
        LESSON_SECONDS
    }
}

pub(in crate::steps) async fn send_ladder_keys(world: &mut TypingWorld) {
    send_keys_of(world, seconds(world), &morning(DAY)).await;
}

/// Types the present line and gets the next one.
pub(in crate::steps) async fn type_line(world: &mut TypingWorld, how: Typed) {
    type_letters(world, how);
    get_line(world).await;
    let share = *world.practice.ladder.shares.last().unwrap();
    assert!(how.holds(share), "{how:?}: {share}");
}

/// Types lines well until the mistake is at a line of that step.
pub(super) async fn reach(world: &mut TypingWorld, name: &str, step: &str) {
    while world.practice.ladder.line(world.practice.ladder.now()) != (name, step) {
        type_line(world, Typed::Well).await;
    }
}

pub(super) async fn end_ladder(world: &mut TypingWorld) {
    end_test_of(world, seconds(world), DAY).await;
}

pub(super) async fn begin_with(world: &mut TypingWorld, names: &[&str]) {
    open_trainer(world).await;
    begin_ladder(world, named_spots(names)).await;
}

/// The mistakes of the lines from that one on.
pub(super) fn turns(world: &TypingWorld, from: usize) -> Vec<&str> {
    let lines = from..world.practice.ladder.lines.len();
    lines.map(|at| world.practice.ladder.line(at).0).collect()
}

/// The names of mistakes, in their order.
pub(super) fn names(list: &Value) -> Vec<&str> {
    let names = list.as_array().unwrap().iter();
    names.map(|one| one["name"].as_str().unwrap()).collect()
}
