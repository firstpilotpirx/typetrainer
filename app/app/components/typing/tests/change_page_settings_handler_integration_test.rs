//! `PUT /api/page-settings`: a choice and wrong bodies.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;
#[cfg(test)]
#[path = "support/call_json.rs"]
mod call_json;

use axum::http::{Method, StatusCode};
use built_in_trainer::built_in_trainer;
use call_json::call_json;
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
        "{}",
        "no json",
    ] {
        let (status, answer) = call_json(&router, Method::PUT, ADDRESS, body.to_owned()).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_ne!(answer["message"].as_str().unwrap(), "", "{body}");
    }

    assert_eq!(taken, (StatusCode::NO_CONTENT, Value::Null));
    let (_, kept) = call_json(&router, Method::GET, ADDRESS, String::new()).await;
    assert_eq!(kept, json!({ "enter_at_line_end": true }));
}
