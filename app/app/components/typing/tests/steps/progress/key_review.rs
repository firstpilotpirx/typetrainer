//! What was typed in a test and how its mistakes ended.

use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};
use typing::{
    JournalRecordEnum, StartTimeValueObject, TestEndEnum, TestEndingValueObject, TestIdValueObject,
    TestLengthValueObject, TestStartValueObject, TestWordsValueObject,
};

use crate::TypingWorld;
use crate::steps::key_journal::OLD_TEST;
use crate::steps::period_typing::TODAY;
use crate::steps::typed_text::{GAP_MS, Part, SECONDS, finish_on, open_trainer, read, show_text};
use crate::steps::typing_test::{DAY, call, end_test_of, morning, send_keys_of};
use crate::steps::word_list::start_trainer;

const THREE_WEEKS_AGO: &str = "2026-06-09";
/// Five mistakes: 1, 2, 3 and 1 letters are erased, and the last one stays.
const FIVE_MISTAKES: [Part<'static>; 5] = [
    ("abcd", "ax⌫bcd", 1),
    ("abcd", "axc⌫⌫bcd", 1),
    ("abcd", "axcd⌫⌫⌫bcd", 1),
    ("abcd", "x⌫abcd", 1),
    ("abcd", "abcx", 1),
];
const TYPED_LINES: usize = 4;
/// How many tests begin on one day, one each hour.
const TESTS_OF_A_DAY: u64 = 10;

fn review_of(id: &str) -> String {
    format!("/api/tests/{id}/review")
}

async fn show_review(world: &mut TypingWorld) {
    world.results = read(world, &review_of(&world.id)).await;
}

async fn type_today(world: &mut TypingWorld, number: u32, parts: &[Part<'_>]) {
    open_trainer(world).await;
    finish_on(world, number, TODAY, GAP_MS, parts).await;
}

#[given(
    "the user typed \"the house\", corrected a wrong \"h\" in \"the\" and left a wrong \"u\" in \"house\""
)]
async fn three_kinds(world: &mut TypingWorld) {
    type_today(world, 1, &[("the house", "tx⌫he hoxse", 1)]).await;
}

#[when("the review of that test is opened")]
async fn opens_review(world: &mut TypingWorld) {
    show_review(world).await;
}

#[then(
    "\"h\" in \"the\" is marked as corrected, \"u\" in \"house\" as left wrong and every other letter as right"
)]
fn three_marks(world: &mut TypingWorld) {
    let run = |letters, mark| json!({ "letters": letters, "mark": mark });
    let expected = json!([
        run("t", "right"),
        run("h", "corrected"),
        run("e ho", "right"),
        run("u", "wrong"),
        run("se", "right"),
    ]);
    assert_eq!(world.results["text"], expected);
}

#[when("the practice ends and its review is opened")]
async fn practice_ends(world: &mut TypingWorld) {
    end_test_of(world, SECONDS, DAY).await;
    show_review(world).await;
}

fn shown_text(world: &TypingWorld) -> String {
    let runs = world.results["text"].as_array().unwrap().iter();
    runs.map(|run| run["letters"].as_str().unwrap()).collect()
}

#[then("the text of all four lines is shown")]
fn all_lines(world: &mut TypingWorld) {
    let ladder = &world.practice.ladder;
    let lines = (0..TYPED_LINES).map(|at| ladder.words(at).join(" ") + " ");
    assert_eq!(shown_text(world), lines.collect::<String>());
}

#[given("the user typed \"through\" with \"p\" for \"o\", erased the \"p\" and typed \"ough\"")]
async fn typed_through(world: &mut TypingWorld) {
    type_today(world, 1, &[("through", "thrp⌫ough", 1)]).await;
}

#[then(
    "the list shows \"through\" with \"o\" typed as \"p\", one erased letter, and that it was corrected"
)]
fn corrected_o(world: &mut TypingWorld) {
    let expected = json!([{
        "word": "through", "at": 3, "needed": "o", "typed": "p", "erased": 1, "corrected": true,
    }]);
    assert_eq!(world.results["mistakes"], expected);
}

#[given("the user typed a test without a mistake")]
async fn without_a_mistake(world: &mut TypingWorld) {
    type_today(world, 1, &[("their house", "their house", 1)]).await;
}

#[then("it says that there were no mistakes")]
fn no_mistakes(world: &mut TypingWorld) {
    assert_eq!(world.results["mistakes"], json!([]));
    assert_eq!(world.results["corrections"]["mistakes"], json!(0));
    assert_eq!(
        world.results["text"],
        json!([{ "letters": "their house", "mark": "right" }])
    );
}

#[given("the user made 5 mistakes, corrected 4 of them and erased 7 letters")]
async fn five_mistakes(world: &mut TypingWorld) {
    type_today(world, 1, &FIVE_MISTAKES).await;
}

#[then(expr = "it shows {int} mistakes, {int} corrected, {int} left and {int} erased letters")]
fn numbers(world: &mut TypingWorld, mistakes: u32, corrected: u32, left: u32, erased: u32) {
    let told = &world.results["corrections"];
    let numbers = ["mistakes", "corrected", "left", "erased"].map(|name| &told[name]);
    let expected = [mistakes, corrected, left, erased].map(Value::from);
    assert_eq!(numbers, expected.each_ref());
}

#[then("the corrections took 0.7 seconds of the 5 minutes")]
fn time_of_corrections(world: &mut TypingWorld) {
    let told = &world.results["corrections"];
    assert_eq!(
        (&told["seconds"], &told["share"]),
        (&json!(0.7), &json!(0.233))
    );
    assert_eq!(world.results["seconds"], json!(SECONDS));
}

#[given("the user typed two tests today, one with 5 mistakes and one with 3")]
async fn two_tests(world: &mut TypingWorld) {
    type_today(world, 1, &FIVE_MISTAKES).await;
    type_today(world, 2, &[("abcd", "abcx", 3)]).await;
}

#[when(expr = "the list of the tests of the {word} is shown")]
async fn lists(world: &mut TypingWorld, period: String) {
    let address = format!("/api/statistics/tests?period={period}&of=tests");
    world.results = read(world, &address).await;
}

#[then("it shows 8 mistakes over it")]
fn eight_mistakes(world: &mut TypingWorld) {
    assert_eq!(world.results["count"], json!(2));
    assert_eq!(world.results["corrections"]["mistakes"], json!(8));
    let rows = world.results["rows"].as_array().unwrap().iter();
    let mut mistakes: Vec<u64> = rows.map(|row| row["mistakes"].as_u64().unwrap()).collect();
    mistakes.sort_unstable();
    assert_eq!(mistakes, [3, 5]);
}

#[given("the user typed a test three weeks ago")]
async fn old_test(world: &mut TypingWorld) {
    type_today(world, 1, &[("about", "about", 1)]).await;
    let parts = [("there", "thexe", 1)];
    finish_on(world, 2, THREE_WEEKS_AGO, GAP_MS, &parts).await;
}

#[when("the user opens that test in the list of the month")]
async fn opens_old_test(world: &mut TypingWorld) {
    lists(world, "month".to_owned()).await;
    let row = world.results["rows"][1].clone();
    assert_eq!(row["started_at"], json!(morning(THREE_WEEKS_AGO)));
    world.id = row["test"].as_str().unwrap().to_owned();
    show_review(world).await;
    world.first_test.1 = row;
}

#[then("its review is shown")]
fn old_review(world: &mut TypingWorld) {
    assert_eq!(shown_text(world), "there");
    assert_eq!(world.results["mistakes"][0]["word"], json!("there"));
    let row = &world.first_test.1;
    for figure in ["started_at", "seconds", "speed", "accuracy"] {
        assert_eq!(world.results[figure], row[figure], "{figure}");
    }
    assert_eq!((&row["mistakes"], &row["left"]), (&json!(1), &json!(1)));
}

#[given("the user closed the page during a test today")]
async fn closed_page(world: &mut TypingWorld) {
    type_today(world, 1, &[("their", "their", 1)]).await;
    world.first_test.0 = world.id.clone();
    let typed = show_text(world, 2, &[("about", "about", 1)]);
    world.typist.write(&typed, GAP_MS);
    send_keys_of(world, SECONDS, &morning(TODAY)).await;
}

#[then("that test is not among them")]
async fn not_listed(world: &mut TypingWorld) {
    let rows = world.results["rows"].as_array().unwrap().iter();
    let tests: Vec<&str> = rows.map(|row| row["test"].as_str().unwrap()).collect();
    assert_eq!(tests, [world.first_test.0.as_str()]);
    let address = review_of(&world.id);
    let (status, _) = call(world, Method::GET, &address, &Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

fn start_of(number: u64) -> String {
    let (day, hour) = (1 + number / TESTS_OF_A_DAY, number % TESTS_OF_A_DAY);
    format!("2026-06-{day:02}T{hour:02}:00:00+01:00")
}

/// The start and the end of a test in which no key was pressed.
fn empty_test(number: u64) -> [JournalRecordEnum; 2] {
    let test = TestIdValueObject::from_numbers(0, number);
    let start = TestStartValueObject {
        length: TestLengthValueObject::from_seconds(60).unwrap(),
        started_at: StartTimeValueObject::from_text(&start_of(number)).unwrap(),
        words: TestWordsValueObject::new(vec!["their".to_owned()]),
        practice: None,
        steps: None,
    };
    let ending = TestEndingValueObject {
        ended: TestEndEnum::Time,
        elapsed_ms: 60_000,
    };
    let started = JournalRecordEnum::TestStarted {
        test: test.clone(),
        start,
    };
    [started, JournalRecordEnum::TestFinished { test, ending }]
}

#[given(expr = "the user typed {int} tests in the month")]
async fn many_tests(world: &mut TypingWorld, tests: u64) {
    open_trainer(world).await;
    let mut records = world.storage.journal.records.lock().unwrap();
    records.extend((0..tests).flat_map(empty_test));
}

#[then(expr = "the newest {int} are listed and the list says that there are {int}")]
fn newest(world: &mut TypingWorld, listed: u64, all: u64) {
    assert_eq!(world.results["count"], json!(all));
    let rows = world.results["rows"].as_array().unwrap().iter();
    let started: Vec<&str> = rows
        .map(|row| row["started_at"].as_str().unwrap())
        .collect();
    let expected: Vec<String> = (all - listed..all).rev().map(start_of).collect();
    assert_eq!(started, expected);
}

#[given("a finished test and a trainer that cannot read its journal")]
async fn closed_journal(world: &mut TypingWorld) {
    without_a_mistake(world).await;
    world.storage.close_journal();
}

#[when("the user opens a review")]
async fn opens_a_review(world: &mut TypingWorld) {
    let address = review_of(&world.id);
    let (status, answer) = call(world, Method::GET, &address, &Value::Null).await;
    world.results = json!([status.as_u16(), answer]);
}

#[then("the trainer answers that the test could not be read")]
fn not_read(world: &mut TypingWorld) {
    let status = StatusCode::INTERNAL_SERVER_ERROR.as_u16();
    assert_eq!(world.results[0], json!(status));
    let message = world.results[1]["message"].as_str().unwrap();
    assert!(message.contains("journal"), "{message}");
}

#[when("the trainer starts and the user opens the review of that test")]
async fn opens_oldest(world: &mut TypingWorld) {
    start_trainer(world).await;
    OLD_TEST.clone_into(&mut world.id);
    show_review(world).await;
}

#[then("its text and its mistakes are shown like those of a new test")]
fn oldest_review(world: &mut TypingWorld) {
    let run = |times, mark| json!({ "letters": "t".repeat(times), "mark": mark });
    let expected = json!({
        "started_at": "2026-01-31T09:30:00+01:00", "seconds": 60,
        "speed": 11.8, "accuracy": 98.333,
        "corrections": {
            "mistakes": 1, "corrected": 0, "left": 1, "erased": 0, "seconds": 0.0, "share": 0.0,
        },
        "text": [run(2, "right"), run(1, "wrong"), run(57, "right")],
        "mistakes": [{
            "word": "t".repeat(60), "at": 2, "needed": "t", "typed": "r", "erased": 0,
            "corrected": false,
        }],
    });
    assert_eq!(world.results, expected);
}
