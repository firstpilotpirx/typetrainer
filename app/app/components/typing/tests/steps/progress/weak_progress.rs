//! How the weak letters, combinations and words get learned over time.

use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::TypingWorld;
use crate::steps::period_typing::TODAY;
use crate::steps::typed_text::{GAP_MS, Part, finish_on, open_trainer, read};

/// A letter, how often it was right and how often wrong.
type Letter<'a> = (&'a str, usize, usize);

const NINE: [&str; 9] = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
const TWO_MONTHS_AGO: &str = "2026-04-30";
const BEFORE_THE_MONTH: &str = "2026-05-15";
const LEARNING_DAYS: [&str; 3] = ["2026-06-10", "2026-06-11", "2026-06-12"];
/// So many letters make this many different combinations of two.
const FIRST_LETTERS: usize = 10;
const LAST_LETTERS: usize = 25;
/// A combination is judged from so many samples on.
const SAMPLES: usize = 5;

fn weak<'a>(names: &[&'a str]) -> Vec<Letter<'a>> {
    names.iter().map(|&name| (name, 40, 10)).collect()
}

fn right<'a>(names: &[&'a str]) -> Vec<Letter<'a>> {
    names.iter().map(|&name| (name, 30, 0)).collect()
}

/// Types a test of letters that stand alone.
async fn type_letters(world: &mut TypingWorld, number: u32, day: &str, letters: &[Letter<'_>]) {
    open_trainer(world).await;
    let parts: Vec<Part<'_>> = letters
        .iter()
        .flat_map(|&(name, right, wrong)| [(name, name, right), (name, "#", wrong)])
        .collect();
    finish_on(world, number, day, GAP_MS, &parts).await;
}

/// Types the same letters on three days, in tests from that number on.
async fn on_three_days(
    world: &mut TypingWorld,
    number: u32,
    days: [&str; 3],
    letters: &[Letter<'_>],
) {
    for (day, number) in days.into_iter().zip(number..) {
        type_letters(world, number, day, letters).await;
    }
}

#[given("\"b\" became weak two months ago and is weak still")]
async fn weak_still(world: &mut TypingWorld) {
    type_letters(world, 1, TWO_MONTHS_AGO, &weak(&["b"])).await;
}

#[when(expr = "the weak {word} of the {word} are shown")]
async fn shows(world: &mut TypingWorld, kind: String, period: String) {
    world.results = read(world, &format!("/api/statistics/weak?period={period}")).await;
    assert!(world.results[&kind].is_object(), "{kind}");
}

/// The names of the listed spots of a kind.
fn names<'a>(world: &'a TypingWorld, kind: &str) -> Vec<&'a str> {
    let rows = world.results[kind]["rows"].as_array().unwrap().iter();
    rows.map(|row| row["name"].as_str().unwrap()).collect()
}

fn letters_count(world: &TypingWorld) -> [&Value; 3] {
    ["weak", "learned", "new"].map(|name| &world.results["letters"][name])
}

#[then("\"b\" is among the weak letters")]
fn b_is_weak(world: &mut TypingWorld) {
    assert_eq!(names(world, "letters"), ["b"]);
    assert_eq!(letters_count(world), [&json!(1), &json!(0), &json!(0)]);
}

#[given("\"r\" was weak two months ago and was learned six weeks ago")]
async fn learned_before(world: &mut TypingWorld) {
    type_letters(world, 1, TWO_MONTHS_AGO, &weak(&["r"])).await;
    let days = ["2026-05-17", "2026-05-18", "2026-05-19"];
    on_three_days(world, 2, days, &right(&["r"])).await;
}

#[then("\"r\" is not shown")]
fn no_r(world: &mut TypingWorld) {
    let letters = &world.results["letters"];
    assert_eq!(letters["judged"], json!(true));
    assert_eq!(
        (&letters["count"], &letters["rows"]),
        (&json!(0), &json!([]))
    );
}

#[given("\"b\" was weak and the user typed it without a mistake only in practice, on three days")]
async fn learned_in_practice(world: &mut TypingWorld) {
    type_letters(world, 1, BEFORE_THE_MONTH, &weak(&["b"])).await;
    world.practice.choose("letters".parse().unwrap());
    on_three_days(world, 2, LEARNING_DAYS, &right(&["b"])).await;
}

#[then("\"b\" is shown as learned")]
fn b_is_learned(world: &mut TypingWorld) {
    let row = json!([{ "name": "b", "then": 80.0, "now": 100.0, "state": "learned" }]);
    assert_eq!(world.results["letters"]["rows"], row);
}

#[given("9 letters were weak a month ago, 4 of them are not weak now, and one other became weak")]
async fn nine_letters(world: &mut TypingWorld) {
    type_letters(world, 1, BEFORE_THE_MONTH, &weak(&NINE)).await;
    on_three_days(world, 2, LEARNING_DAYS, &right(&NINE[..4])).await;
    type_letters(world, 5, "2026-06-20", &weak(&["j"])).await;
}

#[then(expr = "the letters show {int} weak, {int} learned and {int} new")]
fn counts(world: &mut TypingWorld, weak: u32, learned: u32, new: u32) {
    let expected = [weak, learned, new].map(Value::from);
    assert_eq!(letters_count(world), expected.each_ref());
}

#[given("the user began to type two weeks ago and 5 letters are weak")]
async fn new_this_month(world: &mut TypingWorld) {
    type_letters(world, 1, "2026-06-16", &weak(&NINE[..5])).await;
}

#[given(
    expr = "{string} was right in {int} percent when the month began and is right in {int} percent on the last 3 days it was typed"
)]
async fn then_and_now(world: &mut TypingWorld, letter: String, then: usize, now: usize) {
    let of_hundred = |right: usize| [(letter.as_str(), right, 100 - right)];
    type_letters(world, 1, BEFORE_THE_MONTH, &of_hundred(then)).await;
    on_three_days(world, 2, LEARNING_DAYS, &of_hundred(now)).await;
}

#[then(expr = "{string} shows {int} percent then, {int} percent now, and that it is {string}")]
fn row_of(world: &mut TypingWorld, name: String, then: u32, now: u32, state: String) {
    let row = json!({ "then": f64::from(then), "now": f64::from(now), "state": Value::from(state), "name": Value::from(name) });
    assert_eq!(world.results["letters"]["rows"], Value::Array(vec![row]));
}

#[given("the letters \"b\" and \"q\" are weak, \"q\" the more, and \"r\" was learned in the month")]
async fn weak_and_learned(world: &mut TypingWorld) {
    let letters = [("b", 90, 10), ("q", 80, 20), ("r", 70, 30)];
    type_letters(world, 1, BEFORE_THE_MONTH, &letters).await;
    on_three_days(world, 2, LEARNING_DAYS, &right(&["r"])).await;
}

#[then("the weak ones come first, the smallest share now first, and the learned one after them")]
fn in_order(world: &mut TypingWorld) {
    assert_eq!(names(world, "letters"), ["q", "b", "r"]);
}

/// Words of two letters, each a combination of its own.
fn pairs() -> Vec<String> {
    let letters: Vec<char> = ('a'..='z').collect();
    let second = letters[..LAST_LETTERS].iter();
    second
        .flat_map(|second| {
            let first = letters[..FIRST_LETTERS].iter();
            first.map(move |first| format!("{first}{second}"))
        })
        .collect()
}

#[given("250 combinations were weak in the year")]
async fn many_combinations(world: &mut TypingWorld) {
    world.list = pairs();
    open_trainer(world).await;
    let pairs = world.list.clone();
    assert_eq!(pairs.len(), 250);
    for (half, number) in pairs.chunks(pairs.len() / 2).zip(1..) {
        let parts: Vec<Part<'_>> = half
            .iter()
            .map(|pair| (pair.as_str(), "##", SAMPLES))
            .collect();
        finish_on(world, number, "2026-02-10", GAP_MS, &parts).await;
    }
}

#[then(expr = "the first {int} are listed and the list says that there are {int}")]
fn first_ones(world: &mut TypingWorld, listed: usize, all: usize) {
    assert_eq!(world.results["combinations"]["count"], json!(all));
    let mut expected = pairs();
    expected.sort_unstable();
    assert_eq!(names(world, "combinations"), expected[..listed]);
}

#[given("9 letters were weak in the first days of the month and 6 are now")]
async fn fewer(world: &mut TypingWorld) {
    type_letters(world, 1, BEFORE_THE_MONTH, &weak(&NINE)).await;
    type_letters(world, 2, "2026-06-01", &right(&["z"])).await;
    on_three_days(world, 3, LEARNING_DAYS, &right(&NINE[..3])).await;
}

#[then("the line goes from 9 to 6")]
fn nine_to_six(world: &mut TypingWorld) {
    let point = |from, weak| json!({ "from": from, "slot": "two_days", "weak": weak });
    let expected = json!([
        point("2026-06-01", 9),
        point("2026-06-09", 9),
        point("2026-06-11", 6),
    ]);
    assert_eq!(world.results["letters"]["points"], expected);
}

#[given("the weak letters of the month with \"b\" are shown")]
async fn with_b(world: &mut TypingWorld) {
    type_letters(world, 1, "2026-06-05", &[("b", 10, 10)]).await;
    world.practice.choose("letters".parse().unwrap());
    type_letters(world, 2, "2026-06-10", &[("b", 15, 5)]).await;
    shows(world, "letters".to_owned(), "month".to_owned()).await;
    assert_eq!(names(world, "letters"), ["b"]);
}

#[when("the user clicks \"b\"")]
async fn clicks_b(world: &mut TypingWorld) {
    let address = "/api/statistics/weak/spot?period=month&what=letters&name=b";
    world.results = read(world, address).await;
}

#[then("the line shows the share of right \"b\" over the month, tests and practice together")]
fn line_of_b(world: &mut TypingWorld) {
    let point = |from, right| json!({ "from": from, "slot": "two_days", "right": right });
    let expected = json!({ "points": [point("2026-06-05", 50.0), point("2026-06-09", 75.0)] });
    assert_eq!(world.results, expected);
}

#[given("the user typed many words right and none was weak in the week")]
async fn right_words(world: &mut TypingWorld) {
    open_trainer(world).await;
    let parts = [("the", "the", 20), ("about", "about", 20)];
    finish_on(world, 1, TODAY, GAP_MS, &parts).await;
}

#[then("no word was weak in this period, though words were judged")]
fn no_weak_word(world: &mut TypingWorld) {
    let point = json!({ "from": TODAY, "slot": "day", "weak": 0 });
    let expected = json!({
        "weak": 0, "learned": 0, "new": 0, "judged": true, "points": [point], "count": 0,
        "rows": [],
    });
    assert_eq!(world.results["words"], expected);
}

#[given("the user typed one short test")]
async fn one_short_test(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_on(world, 1, TODAY, GAP_MS, &[("the", "txe", 1)]).await;
}

#[then("there are too few samples of every kind")]
fn too_few(world: &mut TypingWorld) {
    for kind in ["letters", "combinations", "words"] {
        let told = &world.results[kind];
        assert_eq!(
            (&told["judged"], &told["count"]),
            (&json!(false), &json!(0)),
            "{kind}"
        );
    }
}
