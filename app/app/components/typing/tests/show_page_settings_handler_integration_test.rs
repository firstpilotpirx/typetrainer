//! `GET /api/page-settings` before any choice.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;
#[cfg(test)]
#[path = "support/call_json.rs"]
mod call_json;

use axum::http::{Method, StatusCode};
use built_in_trainer::built_in_trainer;
use call_json::call_json;
use serde_json::json;

#[tokio::test]
async fn every_choice_is_told_before_one_was_made() {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;

    let answer = call_json(&router, Method::GET, "/api/page-settings", String::new()).await;

    let normal = json!({ "enter_at_line_end": false });
    assert_eq!(answer, (StatusCode::OK, normal));
}
