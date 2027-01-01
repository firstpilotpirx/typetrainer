use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::period_typing::{LETTER_MS, TODAY, type_on};
use super::typed_text::{finish_on, open_trainer, read};
use super::typing_test::call;
use crate::TypingWorld;

/// An earlier day of the month.
const EARLIER: &str = "2026-06-10";
/// The first day of the two that hold it in the progress of the month.
const ITS_SLOT: &str = "2026-06-09";

pub(super) fn address(period: &str, of: &str) -> String {
    format!("/api/statistics?period={period}&of={of}")
}

async fn ask(world: &mut TypingWorld, period: &str) {
    world.results = read(world, &address(period, "tests")).await;
}

async fn ask_about_th(world: &mut TypingWorld, period: &str) {
    let address =
        format!("/api/statistics/spot?period={period}&of=tests&what=combinations&name=th");
    world.results = read(world, &address).await;
}

#[given("the user looked at the statistics of the day after one test")]
async fn looked_at_the_day(world: &mut TypingWorld) {
    type_on(world, 1, TODAY, 40).await;
    ask(world, "day").await;
    counted(world, 1);
}

#[when("the user finishes another test and opens the statistics again")]
async fn another_test(world: &mut TypingWorld) {
    type_on(world, 2, TODAY, 40).await;
    ask(world, "day").await;
}

#[given("the trainer cannot read its journal")]
async fn closed_journal(world: &mut TypingWorld) {
    open_trainer(world).await;
    world.storage.close_journal();
}

#[when("the user opens the statistics")]
async fn opens(world: &mut TypingWorld) {
    let (status, answer) = call(world, Method::GET, &address("month", "tests"), &Value::Null).await;
    world.results = json!([status.as_u16(), answer]);
}

#[then("the trainer answers that the statistics could not be read")]
fn not_read(world: &mut TypingWorld) {
    blames_the_journal(world);
}

/// The last call failed since the journal could not be read, and its message says so.
pub(super) fn blames_the_journal(world: &TypingWorld) {
    let status = StatusCode::INTERNAL_SERVER_ERROR.as_u16();
    assert_eq!(world.results[0], json!(status));
    let message = world.results[1]["message"].as_str().unwrap();
    assert!(message.contains("journal"), "{message}");
}

#[when(expr = "the user asks for the period {string}")]
async fn asks_for(world: &mut TypingWorld, period: String) {
    ask(world, &period).await;
}

#[when("the tables are shown")]
async fn shows_tables(world: &mut TypingWorld) {
    ask(world, "day").await;
}

#[when("the user switches to practice")]
async fn switches_to_practice(world: &mut TypingWorld) {
    world.results = read(world, &address("day", "practice")).await;
}

#[then(expr = "{int} are counted")]
fn counted(world: &mut TypingWorld, tests: u32) {
    assert_eq!(world.results["tests"], json!(tests));
}

#[then("there are no numbers, no points and no rows")]
fn nothing_told(world: &mut TypingWorld) {
    let empty = json!({ "count": 0, "rows": [] });
    let expected = json!({
        "tests": 0, "before": world.results["before"], "points": [],
        "letters": empty, "combinations": empty, "words": empty,
    });
    assert_eq!(world.results, expected);
}

#[then(expr = "the speed of the period is {int}")]
fn speed_now(world: &mut TypingWorld, speed: u32) {
    assert_eq!(world.results["now"]["speed"], json!(f64::from(speed)));
}

#[then(expr = "the speed before it is {int}")]
fn speed_before(world: &mut TypingWorld, speed: u32) {
    assert_eq!(world.results["before"]["speed"], json!(f64::from(speed)));
}

#[then("nothing is told about the week before")]
fn nothing_before(world: &mut TypingWorld) {
    assert_eq!(world.results.get("before"), None);
    assert_eq!(world.results["tests"], json!(2));
}

fn days(world: &TypingWorld) -> Vec<String> {
    let points = world.results["points"].as_array().unwrap();
    assert!(points.iter().all(|point| point["slot"] == "day"));
    let from = points.iter().map(|point| point["from"].as_str().unwrap());
    from.map(str::to_owned).collect()
}

#[then(expr = "the progress has a point for each day of {string}")]
fn point_for_each(world: &mut TypingWorld, listed: String) {
    assert_eq!([days(world).join(", ")], [listed]);
}

#[then(expr = "the progress has a point for each of the {int} days")]
fn ten_points(world: &mut TypingWorld, count: usize) {
    let days = days(world);
    assert_eq!(days.len(), count);
    assert_eq!(days.last().map(String::as_str), Some(TODAY));
}

#[then("\"r\" has 88 percent and 40 words per minute")]
fn r_is_known(world: &mut TypingWorld) {
    let row = json!({ "name": "r", "right": 88.0, "speed": 40.0 });
    let table = &world.results["letters"];
    assert_eq!(table["rows"][0], row);
    assert_eq!(table["count"], json!(2));
}

#[then("\"q\" is not among the letters")]
fn no_q(world: &mut TypingWorld) {
    let row = json!([{ "name": "e", "right": 100.0 }]);
    assert_eq!(world.results["letters"], json!({ "count": 1, "rows": row }));
}

#[then("the table of words is empty")]
fn no_words(world: &mut TypingWorld) {
    assert_eq!(world.results["tests"], json!(1));
    assert_eq!(world.results["words"], json!({ "count": 0, "rows": [] }));
}

#[given("the statistics of the month are shown")]
async fn month_is_shown(world: &mut TypingWorld) {
    open_trainer(world).await;
    let parts = [("the", "the", 4), ("the", "txe", 1), ("of", "of", 5)];
    finish_on(world, 1, EARLIER, LETTER_MS, &parts).await;
    finish_on(world, 2, "2026-06-29", LETTER_MS, &[("the", "the", 5)]).await;
    ask(world, "month").await;
    assert_ne!(world.results["now"]["accuracy"], json!(90.0));
}

#[when("the user picks \"th\"")]
async fn picks(world: &mut TypingWorld) {
    ask_about_th(world, "month").await;
}

#[then("the numbers and the progress are those of \"th\"")]
fn those_of_th(world: &mut TypingWorld) {
    let point = |from, accuracy| {
        json!({
            "from": from, "slot": "two_days",
            "speed": 40.0, "accuracy": accuracy, "consistency": 100.0,
        })
    };
    let expected = json!({
        "now": { "speed": 40.0, "accuracy": 90.0, "consistency": 100.0 },
        "points": [point(ITS_SLOT, 80.0), point("2026-06-29", 100.0)],
    });
    assert_eq!(world.results, expected);
}

#[given("the progress of \"th\" is shown and \"th\" was not typed today")]
async fn th_is_shown(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_on(world, 1, EARLIER, LETTER_MS, &[("the", "the", 5)]).await;
    finish_on(world, 2, TODAY, LETTER_MS, &[("about", "about", 5)]).await;
    ask_about_th(world, "month").await;
    assert_eq!(world.results["now"]["accuracy"], json!(100.0));
}

#[when("the user asks for \"th\" on the day")]
async fn day_for_th(world: &mut TypingWorld) {
    ask_about_th(world, "day").await;
}

#[then("there is nothing about \"th\" in this period")]
fn nothing_about_th(world: &mut TypingWorld) {
    assert_eq!(world.results, json!({ "points": [] }));
}
