//! The date of the computer through the running component.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;

use axum::http::{Method, StatusCode};
use built_in_trainer::{built_in_trainer, call_json};
use jiff::ZonedDateTime;
use serde_json::json;

const TEST: &str = "/api/tests/000000000000000000000000000000aa";

#[tokio::test]
async fn a_test_of_this_minute_was_typed_today() {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;
    let now = ZonedDateTime::now()
        .strftime("%Y-%m-%dT%H:%M:%S%:z")
        .to_string();
    let keys = json!({
        "start": { "seconds": 60, "words": ["their"], "started_at": now },
        "keys": [{
            "seq": 0, "kind": "press", "at_ms": 0, "expected": "t", "typed": "t",
            "word": 0, "position": 0, "correction": false,
        }],
    });
    let end = json!({ "ended": "stopped", "elapsed_ms": 700 });
    for (call, body) in [("keys", keys), ("finish", end)] {
        let path = format!("{TEST}/{call}");
        let (status, answer) = call_json(&router, Method::POST, &path, body.to_string()).await;
        assert!(status.is_success(), "{answer}");
    }

    // WHY: midnight can pass between the test and the question, so the week is asked for.
    let week = "/api/statistics?period=week&of=tests";
    let (status, answer) = call_json(&router, Method::GET, week, String::new()).await;

    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["tests"], 1);
}
