//! `PUT /api/page-settings`: a choice and wrong bodies.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;

use axum::http::{Method, StatusCode};
use built_in_trainer::{built_in_trainer, call_json};
use serde_json::{Value, json};

const ADDRESS: &str = "/api/page-settings";

#[tokio::test]
async fn a_wrong_body_is_refused_and_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;
    let on = r#"{"enter_at_line_end":true}"#.to_owned();
    let taken = call_json(&router, Method::PUT, ADDRESS, on).await;

    for body in [
        r#"{"enter_at_line_end":"no"}"#,
        r#"{"enter_at_line_end":false,"colour":"red"}"#,
        r#"{"keyboard":"ball"}"#,
        r#"{"enter_at_line_end":false,"layout":"workman"}"#,
        "no json",
    ] {
        let (status, answer) = call_json(&router, Method::PUT, ADDRESS, body.to_owned()).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_ne!(answer["message"].as_str().unwrap(), "", "{body}");
    }

    assert_eq!(taken, (StatusCode::NO_CONTENT, Value::Null));
    let (_, kept) = call_json(&router, Method::GET, ADDRESS, String::new()).await;
    let expected = json!({
        "enter_at_line_end": true,
        "keyboard": "standard",
        "layout": "qwerty",
        "keyboard_in_lessons": false,
        "keyboard_in_tests": false,
    });
    assert_eq!(kept, expected);
}

#[tokio::test]
async fn a_change_without_a_choice_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;
    let choices = json!({
        "enter_at_line_end": true,
        "keyboard": "dactyl_3x6",
        "layout": "colemak",
        "keyboard_in_lessons": false,
        "keyboard_in_tests": true,
    });
    let (all, _) = call_json(&router, Method::PUT, ADDRESS, choices.to_string()).await;

    let (none, _) = call_json(&router, Method::PUT, ADDRESS, "{}".to_owned()).await;

    assert_eq!([all, none], [StatusCode::NO_CONTENT; 2]);
    let (_, kept) = call_json(&router, Method::GET, ADDRESS, String::new()).await;
    assert_eq!(kept, choices);
}
