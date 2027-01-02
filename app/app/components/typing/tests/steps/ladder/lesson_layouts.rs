//! The letters of a lesson by the layout the user picked.

use std::collections::BTreeSet;

use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::ladder_typing::{begin_lesson, mix_of};
use super::lesson_courses::course;
use crate::TypingWorld;
use crate::steps::typed_text::open_trainer;

/// The id of a layout by its name on the screen.
fn id_of(layout: &str) -> String {
    layout.to_lowercase().replace('-', "_")
}

/// The single letters of a part of the shown course, in the order of the lessons.
fn row(world: &TypingWorld, id: &str) -> Vec<String> {
    let mut parts = world.results["parts"].as_array().unwrap().iter();
    let part = parts.find(|part| part["id"] == id).unwrap();
    let lessons = part["lessons"].as_array().unwrap().iter();
    lessons
        .filter(|lesson| lesson["mix"] == json!(false))
        .map(|lesson| lesson["name"].as_str().unwrap().to_owned())
        .collect()
}

/// The letters of a scenario or of a row in the order of the alphabet, each as often as it stands.
fn sorted<'a>(letters: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut letters: Vec<String> = letters.into_iter().map(str::to_owned).collect();
    letters.sort_unstable();
    letters
}

fn assert_holds(row: &[String], letters: &str) {
    assert_eq!(
        sorted(row.iter().map(String::as_str)),
        sorted(letters.split(' '))
    );
}

#[given(expr = "the layout is {word}")]
fn layout_is(world: &mut TypingWorld, layout: String) {
    world.practice.layout = Some(id_of(&layout));
}

#[given(expr = "the course of letters is open in {word}")]
#[when(regex = r"^the user picks (QWERTY|Colemak|Colemak-DH|Dvorak)$")]
async fn picks(world: &mut TypingWorld, layout: String) {
    layout_is(world, layout);
    open_trainer(world).await;
    world.results = course(world, "letters").await;
}

#[when("the user starts the mix of the left hand")]
async fn left_hand(world: &mut TypingWorld) {
    begin_lesson(world, &mix_of("letters", "left-hand")).await;
}

#[then(expr = "the home row holds {string} and begins with {string} and {string}")]
fn home_row(world: &mut TypingWorld, letters: String, first: String, second: String) {
    let row = row(world, "home-row");
    assert_holds(&row, &letters);
    assert_eq!(row[..2], [first, second]);
}

#[then(expr = "the top row holds {string} and the bottom row {string}")]
fn other_rows(world: &mut TypingWorld, top: String, bottom: String) {
    assert_holds(&row(world, "top-row"), &top);
    assert_holds(&row(world, "bottom-row"), &bottom);
}

#[then(expr = "it trains the letters {string} only")]
fn trains_only(world: &mut TypingWorld, letters: String) {
    let ladder = &world.practice.ladder;
    assert_eq!(sorted(ladder.names()), sorted(letters.split(' ')));
    assert_eq!(ladder.layout, Value::from(world.practice.layout.clone()));
}

#[then(expr = "each line trains another one of the letters {string}")]
fn each_another(world: &mut TypingWorld, letters: String) {
    let ladder = &world.practice.ladder;
    let typed = letters.split(' ').count();
    let trained: BTreeSet<&str> = (0..typed).map(|at| ladder.line(at).0).collect();
    assert_eq!(trained, letters.split(' ').collect());
}
