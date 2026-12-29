//! Types a test the way the page reports it.

use std::net::SocketAddr;

use serde_json::{Value, json};

use super::answer::{get, post};

const LETTER_MS: usize = 200;
const HOLD_MS: usize = 50;
/// The letter of the text that is typed wrong.
const MISTAKE: usize = 1;

/// Types the first word of a new test, one letter of it wrong, and ends the test.
/// Gives the id of the test and its results.
pub(crate) async fn type_a_test(trainer: SocketAddr) -> (String, Value) {
    let new = post(trainer, "/api/tests", &json!({ "seconds": 60 })).await;
    assert_eq!(new.status, 200, "{}", new.body);
    let test: Value = serde_json::from_str(&new.body).unwrap();
    let id = test["id"].as_str().unwrap().to_owned();
    let word = format!("{} ", test["words"][0].as_str().unwrap());

    let start = json!({
        "seconds": 60, "words": test["words"], "started_at": "2026-01-31T09:30:00+01:00",
    });
    let batch = json!({ "start": start, "keys": keys(&word) });
    let recorded = post(trainer, &format!("/api/tests/{id}/keys"), &batch).await;
    assert_eq!(recorded.status, 204, "{}", recorded.body);

    let end = json!({ "ended": "stopped", "elapsed_ms": word.len() * LETTER_MS });
    let finished = post(trainer, &format!("/api/tests/{id}/finish"), &end).await;
    assert_eq!(finished.status, 200, "{}", finished.body);
    (id, serde_json::from_str(&finished.body).unwrap())
}

/// The results of a test, asked for again.
pub(crate) async fn results(trainer: SocketAddr, id: &str) -> Value {
    let answer = get(trainer, &format!("/api/tests/{id}/results"))
        .await
        .unwrap();
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn keys(word: &str) -> Vec<Value> {
    let mut keys = Vec::new();
    for (position, letter) in word.chars().enumerate() {
        let typed = if position == MISTAKE { '#' } else { letter };
        for (kind, held) in [("press", 0), ("release", HOLD_MS)] {
            keys.push(json!({
                "seq": keys.len(), "kind": kind, "at_ms": position * LETTER_MS + held,
                "expected": letter, "typed": typed, "word": 0, "position": position,
                "correction": false,
            }));
        }
    }
    keys
}
