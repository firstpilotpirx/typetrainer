//! An invented journal of tests typed some days ago.

use jiff::{ToSpan as _, ZonedDateTime};
use serde_json::{Value, json};

const WORDS: [&str; 4] = ["their", "about", "the", "this"];
const TIMES: usize = 6;
const SECONDS: usize = 60;
const LETTER_MS: usize = 200;
/// Every so many letters one is typed wrong.
const MISTAKE_EVERY: usize = 9;
/// How many of its mistakes the user corrects: every second one.
const CORRECTED_EVERY: usize = 2;

/// The lines of one finished test for each of these days, the oldest first.
pub(crate) fn journal_of(days_ago: &[i64]) -> String {
    let today = ZonedDateTime::now().date();
    days_ago
        .iter()
        .zip(1..)
        .flat_map(|(&days, number)| {
            let day = today.checked_sub(days.days()).unwrap();
            lines(&format!("{number:032x}"), &format!("{day}T09:30:00+01:00"))
        })
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn lines(test: &str, started_at: &str) -> Vec<Value> {
    let words = WORDS.repeat(TIMES);
    let mut lines = vec![json!({
        "type": "test_started", "v": 1, "test": test, "mode": "normal", "seconds": SECONDS,
        "started_at": started_at, "words": words,
    })];
    let places = words.iter().zip(0..).flat_map(|(word, at)| {
        let letters = word.chars().chain([' ']).zip(0..);
        letters.map(move |(letter, position)| (at, position, letter))
    });
    let presses = places.enumerate().flat_map(|(number, place)| {
        let typed = presses_at(number, place.2);
        typed.into_iter().map(move |typed| (place, typed))
    });
    for (seq, ((word, position, letter), typed)) in presses.enumerate() {
        lines.push(json!({
            "type": "key", "v": 1, "test": test, "seq": seq, "kind": "press",
            "at_ms": seq * LETTER_MS, "expected": letter, "typed": typed, "word": word,
            "position": position, "correction": false,
        }));
    }
    lines.push(json!({
        "type": "test_finished", "v": 1, "test": test, "ended": "time", "elapsed_ms": SECONDS * 1_000,
    }));
    lines
}

/// What is typed at the place of that number: its letter, or a wrong one and sometimes its
/// correction.
fn presses_at(number: usize, letter: char) -> Vec<String> {
    let right = letter.to_string();
    if number % MISTAKE_EVERY != 1 {
        return vec![right];
    }
    let mut typed = vec!["#".to_owned()];
    if (number / MISTAKE_EVERY).is_multiple_of(CORRECTED_EVERY) {
        typed.extend(["Backspace".to_owned(), right]);
    }
    typed
}
