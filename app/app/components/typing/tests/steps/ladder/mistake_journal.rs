//! What the journal holds about practice of mistakes.

use cucumber::{given, then, when};
use serde_json::{Value, json};
use typing::{
    JournalRecordEnum, LadderLineValueObject, LayoutEnum, LessonMarkValueObject,
    TestLengthValueObject, TestStartValueObject,
};

use super::ladder_typing::{
    LESSON_SECONDS, Typed, begin_ladder, begin_lesson, end_ladder, lesson_of, mix_of, named_spots,
    type_line,
};
use crate::TypingWorld;
use crate::steps::key_journal::{lines, recorded_keys};
use crate::steps::period_typing::TODAY;
use crate::steps::progress_statistics::address;
use crate::steps::typed_text::{SECONDS, open_trainer, read, report_of_all, report_of_this};
use crate::steps::typing_test::end_test_of;
use crate::steps::word_list::start_trainer;

/// The typed lines of a scenario.
const LINES: usize = 4;

/// A fact about practice as far as the scenarios ask: a line with its mistake, its step and how
/// many words it has, or the word a key belongs to.
#[derive(Debug, PartialEq, Eq)]
enum Fact {
    Line(String, String, usize),
    Key(usize),
}

fn told(line: &Value) -> Fact {
    Fact::Line(
        line["name"].as_str().unwrap().to_owned(),
        line["step"].as_str().unwrap().to_owned(),
        line["words"].as_array().unwrap().len(),
    )
}

fn held(line: &LadderLineValueObject) -> Fact {
    let step = format!("{:?}", line.step).to_lowercase();
    Fact::Line(line.spot.name.clone(), step, line.words.len())
}

fn in_memory(world: &TypingWorld) -> Vec<Fact> {
    let records = world.storage.journal.records.lock().unwrap();
    let facts = records.iter().flat_map(|record| match record {
        JournalRecordEnum::TestStarted { start, .. } => start
            .steps
            .iter()
            .flat_map(|steps| &steps.lines)
            .map(held)
            .collect(),
        JournalRecordEnum::LineAdded { line, .. } => vec![held(line)],
        JournalRecordEnum::Key { key, .. } => vec![Fact::Key(key.place.word.try_into().unwrap())],
        JournalRecordEnum::TestFinished { .. } => Vec::new(),
    });
    facts.collect()
}

fn in_the_file(world: &mut TypingWorld) -> Vec<Fact> {
    let facts = lines(world)
        .into_iter()
        .flat_map(|line| match line["type"].as_str() {
            Some("test_started") => {
                assert_eq!(
                    (&line["mode"], line.get("practice")),
                    (&json!("practice"), None)
                );
                line["steps"]["lines"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(told)
                    .collect()
            }
            Some("line_added") => vec![told(&line)],
            Some("key") => vec![Fact::Key(
                line["word"].as_u64().unwrap().try_into().unwrap(),
            )],
            _ => Vec::new(),
        });
    facts.collect()
}

async fn type_four_lines(world: &mut TypingWorld) {
    begin_ladder(world, named_spots(&["b", "ob"])).await;
    for _ in 0..LINES {
        type_line(world, Typed::Well).await;
    }
}

#[given("the user typed four lines of practice of mistakes")]
async fn four_lines(world: &mut TypingWorld) {
    open_trainer(world).await;
    type_four_lines(world).await;
}

#[given("the user typed four lines of practice of mistakes with a journal in a folder")]
async fn four_lines_in_a_folder(world: &mut TypingWorld) {
    start_trainer(world).await;
    type_four_lines(world).await;
}

#[when("the practice ends")]
async fn practice_ends(world: &mut TypingWorld) {
    end_ladder(world).await;
}

#[then("the journal names the mistake and the step of each line and holds the keys of all four")]
fn names_each_line(world: &mut TypingWorld) {
    let facts = if world.storage.folder.is_some() {
        in_the_file(world)
    } else {
        in_memory(world)
    };
    let expected: Vec<Fact> = world.practice.ladder.lines.iter().map(told).collect();
    let mut text_words = 0;
    let mut named = Vec::new();
    let mut typed = 0;
    for fact in facts {
        match fact {
            Fact::Key(at) => {
                assert!(at < text_words, "a key before its line");
                typed += 1;
            }
            line @ Fact::Line(_, _, count) => {
                text_words += count;
                named.push(line);
            }
        }
    }
    assert_eq!(named, expected);
    assert_eq!(typed, world.typist.keys().len());
}

#[given("the user started the mix of the home row with a journal in a folder")]
async fn mix_in_a_folder(world: &mut TypingWorld) {
    start_trainer(world).await;
    begin_lesson(world, &mix_of("letters", "home-row")).await;
}

/// The one start of a test in the file of the journal.
fn only_start(world: &mut TypingWorld) -> Value {
    let mut begun = lines(world);
    begun.retain(|line| line["type"] == "test_started");
    assert_eq!(begun.len(), 1);
    begun.remove(0)
}

/// The start the journal in memory begins with.
fn first_start(world: &TypingWorld) -> TestStartValueObject {
    let records = world.storage.journal.records.lock().unwrap();
    let Some(JournalRecordEnum::TestStarted { start, .. }) = records.first() else {
        panic!("no start: {records:?}");
    };
    start.clone()
}

#[then("the journal names that practice a lesson and the mix of the home row")]
fn names_the_mix(world: &mut TypingWorld) {
    if world.storage.folder.is_some() {
        let begun = only_start(world);
        let mark = json!({ "capitals": false, "mix": "home-row" });
        assert_eq!(begun["steps"]["lesson"], mark);
        assert_eq!(begun["seconds"], json!(LESSON_SECONDS));
        return;
    }
    let start = first_start(world);
    let mark = LessonMarkValueObject {
        capitals: false,
        mix: Some("home-row".to_owned()),
    };
    assert_eq!(start.steps.as_ref().unwrap().lesson, Some(mark));
    assert_eq!(start.length, TestLengthValueObject::of_lesson());
}

#[given(expr = "the user started the lesson of {string}")]
async fn started(world: &mut TypingWorld, name: String) {
    begin_lesson(world, &lesson_of(&[name.as_str()])).await;
}

#[given(expr = "the user started the lesson of {string} with a journal in a folder")]
async fn started_in_a_folder(world: &mut TypingWorld, name: String) {
    start_trainer(world).await;
    started(world, name).await;
}

#[then("the journal names Colemak with that lesson")]
fn names_colemak(world: &mut TypingWorld) {
    if world.storage.folder.is_some() {
        let begun = only_start(world);
        assert_eq!(begun["steps"]["spots"][0]["name"], json!("t"));
        assert_eq!(begun["steps"]["layout"], json!("colemak"));
        return;
    }
    let start = first_start(world);
    let steps = start.steps.as_ref().unwrap();
    assert_eq!(steps.spots[0].name, "t");
    assert_eq!(steps.layout, Some(LayoutEnum::Colemak));
}

#[given("the user finished only practice of mistakes today")]
async fn only_practice(world: &mut TypingWorld) {
    open_trainer(world).await;
    begin_ladder(world, named_spots(&["b", "ob"])).await;
    world.typist.letter(0, true);
    end_test_of(world, SECONDS, TODAY).await;
}

#[when("the user opens the statistics of the day")]
async fn opens_the_day(world: &mut TypingWorld) {
    let [tests, practice] = ["tests", "practice"].map(|of| address("day", of));
    world.results = json!([read(world, &tests).await, read(world, &practice).await]);
}

#[then("there is no normal test, and one practice under Practice")]
fn one_practice(world: &mut TypingWorld) {
    assert_eq!(world.results[0]["tests"], json!(0));
    assert_eq!(world.results[1]["tests"], json!(1));
}

/// The results with the trained mistakes, and the samples over all tests and of this practice.
async fn counted(world: &TypingWorld) -> Value {
    let results = read(world, &format!("/api/tests/{}/results", world.id)).await;
    json!([
        results,
        report_of_all(world).await,
        report_of_this(world).await
    ])
}

#[given("a journal with a finished practice of mistakes")]
async fn finished_practice(world: &mut TypingWorld) {
    four_lines_in_a_folder(world).await;
    end_ladder(world).await;
    world.first_test.1 = counted(world).await;
    let samples = &world.first_test.1[2]["keyboard_letters"];
    assert!(world.first_test.1[0]["trained"].is_array() && !samples.is_null());
}

#[when("the trainer is started again")]
async fn starts_again(world: &mut TypingWorld) {
    start_trainer(world).await;
}

#[then("its results, its trained mistakes and its samples are the same as before")]
async fn same_as_before(world: &mut TypingWorld) {
    assert_eq!(counted(world).await, world.first_test.1);
}

#[then("the journal holds every key once")]
fn every_key_once(world: &mut TypingWorld) {
    assert_eq!(recorded_keys(world), world.typist.keys());
}
