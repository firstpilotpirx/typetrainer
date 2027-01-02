//! `GET` and `POST /api/lessons` with the built-in words.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;

use axum::http::{Method, StatusCode};
use built_in_trainer::{built_in_trainer, call_json};
use serde_json::{Value, json};

#[cfg(test)]
async fn start(body: &Value) -> (StatusCode, Value) {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;
    call_json(&router, Method::POST, "/api/lessons", body.to_string()).await
}

#[tokio::test]
async fn every_course_has_its_lessons() {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;

    let (status, answer) = call_json(&router, Method::GET, "/api/lessons", String::new()).await;

    assert_eq!(status, StatusCode::OK);
    let courses = answer["courses"].as_array().unwrap().iter();
    let counts: Vec<Value> = courses
        .map(|course| json!([course["what"], course["passed"], course["total"]]))
        .collect();
    let expected = [
        ("letters", 32),
        ("combinations", 196),
        ("words", 3),
        ("numbers", 13),
        ("symbols", 36),
    ];
    assert_eq!(
        counts,
        expected.map(|(what, total)| json!([what, 0, total]))
    );
    let first = json!({ "name": "f", "mix": false, "state": "new" });
    assert_eq!(answer["courses"][0]["next"], first);
}

#[tokio::test]
async fn a_lesson_says_what_it_is() {
    let (status, letter) = start(&json!({ "what": "letters", "items": ["b"] })).await;
    let (_, mix) = start(&json!({ "what": "words", "mix": "long", "capitals": true })).await;

    assert_eq!(status, StatusCode::OK, "{letter}");
    assert_eq!(letter["seconds"], 3_600);
    assert_eq!(letter["spots"], json!([{ "what": "letters", "name": "b" }]));
    assert_eq!(letter["lines"].as_array().unwrap().len(), 3);
    assert_eq!(letter["lesson"], json!({ "capitals": false }));
    assert_eq!(mix["lesson"], json!({ "capitals": true, "mix": "long" }));
    assert_eq!(mix["spots"].as_array().unwrap().len(), 6);
}

#[tokio::test]
async fn a_wrong_lesson_is_refused_with_its_reason() {
    let bodies = [
        (json!({ "what": "letters" }), "either items or mix"),
        (
            json!({ "what": "letters", "items": ["b"], "mix": "home-row" }),
            "either items or mix",
        ),
        (json!({ "what": "letters", "items": [] }), "at least one"),
        (json!({ "what": "letters", "items": ["b", "b"] }), "twice"),
        (json!({ "what": "combinations", "items": ["qz"] }), "\"qz\""),
        (json!({ "what": "letters", "mix": "row" }), "no group"),
        (json!({ "what": "words", "mix": "all" }), "no group"),
        (
            json!({ "what": "numbers", "items": ["7"], "capitals": true }),
            "capital",
        ),
        (json!({ "what": "games", "items": ["b"] }), "games"),
        (
            json!({ "what": "letters", "items": ["b"], "seconds": 60 }),
            "seconds",
        ),
    ];
    for (body, reason) in bodies {
        let (status, answer) = start(&body).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        let message = answer["message"].as_str().unwrap();
        assert!(message.contains(reason), "{body}: {message}");
    }
}
