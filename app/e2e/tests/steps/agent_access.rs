//! Steps of the `agent-access` capability.

use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::E2eWorld;
use crate::support::answer::get;
use crate::support::journal::journal_of;
use crate::support::user::SETTINGS_FILE;

/// How many days ago the tests of the last 30 days were typed.
const LAST_DAYS: [i64; 3] = [1, 8, 20];
/// The same for the months before.
const MONTHS_BEFORE: [i64; 4] = [35, 50, 95, 160];
const PERIODS: [&str; 5] = ["day", "week", "month", "year", "all"];
const LETTER: &str = "t";
const JOURNAL: &str = ".local/share/typetrainer/journal.jsonl";

#[given("the journal holds 3 tests of the last 30 days")]
fn last_days(world: &mut E2eWorld) {
    write_journal(world, &LAST_DAYS);
}

#[given("a journal of several months")]
fn several_months(world: &mut E2eWorld) {
    world.write_settings("");
    write_journal(world, &[MONTHS_BEFORE.as_slice(), &LAST_DAYS].concat());
}

fn write_journal(world: &mut E2eWorld, days_ago: &[i64]) {
    world.write_file(JOURNAL, &journal_of(days_ago));
}

#[given("the user never typed a test")]
#[given("the trainer is installed")]
fn new_home(world: &mut E2eWorld) {
    assert_eq!(files(world), 0);
}

/// How many files and folders the home folder holds.
fn files(world: &mut E2eWorld) -> usize {
    std::fs::read_dir(world.home()).unwrap().count()
}

#[when("the agent asks for the statistics of the month")]
async fn asks_for_month(world: &mut E2eWorld) {
    world.ask_statistics(&["--period", "month"]).await;
}

#[when("the agent asks for the statistics")]
async fn asks(world: &mut E2eWorld) {
    world.ask_statistics(&[]).await;
}

#[when("the agent asks for a period that does not exist")]
async fn asks_for_wrong_period(world: &mut E2eWorld) {
    world.ask_statistics(&["--period", "decade"]).await;
}

#[when("the command and the page are asked for the same period and the same letter")]
async fn asks_both(world: &mut E2eWorld) {
    let whole = ["--period", "year", "--of", "tests", "--rows", "0"];
    let letter = ["--period", "year", "--what", "letters", "--name", LETTER];
    world.ask_statistics(&whole).await;
    world.ask_statistics(&letter).await;
    let of_letter = format!("/spot?period=year&of=tests&what=letters&name={LETTER}");
    for path in ["?period=year&of=tests", &of_letter] {
        let answer = get(world.address(), &format!("/api/statistics{path}")).await;
        let body = answer.unwrap().body;
        world.results.push(serde_json::from_str(&body).unwrap());
    }
}

#[then("the command prints them as JSON and ends without an error")]
fn prints_month(world: &mut E2eWorld) {
    let statistics = printed(world, 0);
    assert_eq!(statistics["tests"], 3);
    assert!(statistics["now"]["speed"].as_f64().unwrap() > 0.0);
    assert_eq!(statistics["points"].as_array().unwrap().len(), 3);
    assert!(statistics["letters"]["count"].as_u64().unwrap() > 0);
}

/// The JSON of a command that ended well and said nothing about errors.
fn printed(world: &E2eWorld, at: usize) -> Value {
    let ended = &world.commands[at];
    assert_eq!((ended.code, ended.errors.as_str()), (Some(0), ""));
    serde_json::from_str(&ended.printed).unwrap()
}

#[then("both give the same numbers")]
fn same_numbers(world: &mut E2eWorld) {
    let of_command = [printed(world, 0), printed(world, 1)];
    assert_eq!(
        of_command[0]["tests"],
        LAST_DAYS.len() + MONTHS_BEFORE.len()
    );
    for statistics in &of_command {
        assert!(statistics["now"]["accuracy"].is_f64(), "{statistics}");
    }
    assert_eq!(world.results, of_command);
}

#[then("the command prints statistics without tests")]
fn no_tests(world: &mut E2eWorld) {
    let table = json!({ "count": 0, "rows": [] });
    let nothing = json!({
        "tests": 0, "points": [], "letters": table, "combinations": table, "words": table,
    });
    assert_eq!(printed(world, 0), nothing);
}

#[then("it makes no file")]
fn no_file(world: &mut E2eWorld) {
    assert_eq!(files(world), 0);
}

#[then("the command prints on the error output which periods there are")]
fn names_periods(world: &mut E2eWorld) {
    let ended = &world.commands[0];
    assert_eq!(ended.printed, "");
    for period in PERIODS {
        assert!(ended.errors.contains(period), "{period}: {}", ended.errors);
    }
}

#[then("it ends with an error")]
fn ends_with_error(world: &mut E2eWorld) {
    assert_eq!(world.commands[0].code, Some(2));
}

#[given("the settings cannot be read")]
fn broken_settings(world: &mut E2eWorld) {
    world.write_file(SETTINGS_FILE, "port: [");
}

#[given("the word list cannot be read")]
fn missing_words(world: &mut E2eWorld) {
    world.write_settings("words_file: /no/such/words.txt\n");
}

/// A folder stands where the journal should be.
#[given("the journal cannot be read")]
fn folder_as_journal(world: &mut E2eWorld) {
    world.write_file(&format!("{JOURNAL}/inside.txt"), "");
}

#[then("the command prints the reason on the error output only")]
fn prints_reason(world: &mut E2eWorld) {
    let ended = &world.commands[0];
    assert_eq!(ended.printed, "");
    assert!(!ended.errors.trim().is_empty());
}

#[then("it ends with an error of the trainer")]
fn ends_with_own_error(world: &mut E2eWorld) {
    assert_eq!(world.commands[0].code, Some(1));
}
