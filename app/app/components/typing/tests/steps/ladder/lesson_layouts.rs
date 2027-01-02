//! The letters of a lesson by the layout the user picked.

use std::convert::Infallible;
use std::str::FromStr;

use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::ladder_typing::{
    Typed, begin_lesson, lesson_of, mix_of, send_ladder_keys, type_letters, type_line,
};
use super::lesson_courses::{course, letter, pass, passed_in_a_folder};
use crate::TypingWorld;
use crate::steps::key_journal::journal_file;
use crate::steps::typed_text::open_trainer;
use crate::steps::word_list::start_trainer;

/// What an older version left out of the start of a practice.
const LAYOUT_FIELD: &str = r#","layout":"qwerty""#;

/// The id of a layout, read from its name on the screen.
struct LayoutId(String);

impl FromStr for LayoutId {
    type Err = Infallible;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Ok(Self(name.to_lowercase().replace('-', "_")))
    }
}

/// The letters a scenario lists, in the order of the alphabet.
struct Letters(Vec<String>);

impl FromStr for Letters {
    type Err = Infallible;

    fn from_str(listed: &str) -> Result<Self, Self::Err> {
        Ok(Self(sorted(listed.split(' '))))
    }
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

fn assert_holds(row: &[String], Letters(letters): Letters) {
    assert_eq!(sorted(row.iter().map(String::as_str)), letters);
}

#[given(expr = "the layout is {word}")]
fn layout_is(world: &mut TypingWorld, layout: LayoutId) {
    world.practice.layout = Some(layout.0);
}

#[given(expr = "the course of letters is open in {word}")]
#[when(regex = r"^the user picks (QWERTY|Colemak|Colemak-DH|Dvorak)$")]
async fn picks(world: &mut TypingWorld, layout: LayoutId) {
    layout_is(world, layout);
    open_trainer(world).await;
    world.results = course(world, "letters").await;
}

#[when("the user starts the mix of the left hand")]
async fn left_hand(world: &mut TypingWorld) {
    begin_lesson(world, &mix_of("letters", "left-hand")).await;
}

#[then(expr = "the home row holds {string} and begins with {string} and {string}")]
fn home_row(world: &mut TypingWorld, letters: Letters, first: String, second: String) {
    let row = row(world, "home-row");
    assert_holds(&row, letters);
    assert_eq!(row[..2], [first, second]);
}

#[then(expr = "the top row holds {string} and the bottom row {string}")]
fn other_rows(world: &mut TypingWorld, top: Letters, bottom: Letters) {
    assert_holds(&row(world, "top-row"), top);
    assert_holds(&row(world, "bottom-row"), bottom);
}

#[then(expr = "it trains the letters {string} only")]
fn trains_only(world: &mut TypingWorld, letters: Letters) {
    let Letters(letters) = letters;
    let ladder = &world.practice.ladder;
    assert_eq!(sorted(ladder.names()), letters);
    assert_eq!(ladder.layout, Value::from(world.practice.layout.clone()));
}

#[then(expr = "each line trains another one of the letters {string}")]
fn each_another(world: &mut TypingWorld, letters: Letters) {
    let Letters(letters) = letters;
    let ladder = &world.practice.ladder;
    let trained = (0..letters.len()).map(|at| ladder.line(at).0);
    assert_eq!(sorted(trained), letters);
}

#[given(expr = "the user passed the lesson of {string} in {word}")]
async fn passed_in(world: &mut TypingWorld, name: String, layout: LayoutId) {
    layout_is(world, layout);
    pass(world, &lesson_of(&[name.as_str()])).await;
}

/// The same journal without what came later.
#[given(expr = "the journal of an older version holds a passed lesson of {string}")]
async fn passed_before_layouts(world: &mut TypingWorld, name: String) {
    passed_in_a_folder(world, name).await;
    let file = journal_file(world);
    let journal = std::fs::read_to_string(&file).unwrap();
    let old = journal.replace(LAYOUT_FIELD, "");
    assert!(old.contains("\"lesson\"") && !old.contains("\"layout\""));
    std::fs::write(file, old).unwrap();
    start_trainer(world).await;
}

#[given("the user types a line of the mix of the home row with a journal in a folder")]
async fn types_in_the_mix(world: &mut TypingWorld) {
    start_trainer(world).await;
    begin_lesson(world, &mix_of("letters", "home-row")).await;
    type_letters(world, Typed::Well);
    send_ladder_keys(world).await;
}

#[when("the user picks Dvorak and opens the course of combinations")]
async fn combinations_in_dvorak(world: &mut TypingWorld) {
    layout_is(world, LayoutId("dvorak".to_owned()));
    world.results = course(world, "combinations").await;
}

#[then(expr = "the lesson of {string} is new")]
async fn is_new(world: &mut TypingWorld, name: String) {
    assert_eq!(letter(world, &name).await["state"], "new");
}

#[then("it is passed again once QWERTY is picked")]
async fn passed_again(world: &mut TypingWorld) {
    layout_is(world, LayoutId("qwerty".to_owned()));
    assert_eq!(letter(world, "t").await["state"], "passed");
}

#[then(expr = "the lesson of {string} is passed in {word} and new in {word}")]
async fn passed_only_in(world: &mut TypingWorld, name: String, passed: LayoutId, new: LayoutId) {
    for (layout, state) in [(passed, "passed"), (new, "new")] {
        layout_is(world, layout);
        let lesson = letter(world, &name).await;
        assert_eq!(lesson["state"], state, "{:?}", world.practice.layout);
    }
}

/// The first three lines were made before the trainer stopped.
#[then(expr = "the lines made from then on hold letters of {string} only")]
async fn later_lines_hold(world: &mut TypingWorld, letters: String) {
    let before = 3;
    for _ in 0..letters.split(' ').count() {
        type_line(world, Typed::Well).await;
    }
    let ladder = &world.practice.ladder;
    for at in before..ladder.lines.len() {
        let words = ladder.words(at).concat();
        assert!(words.chars().all(|one| letters.contains(one)), "{words}");
    }
}
