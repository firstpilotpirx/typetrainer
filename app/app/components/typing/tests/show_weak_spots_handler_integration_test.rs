//! `GET /api/weak-spots` and `GET /api/practice/mistakes` with a journal that is new.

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
async fn nothing_typed_gives_too_few_samples_everywhere() {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;
    let get = |path| call_json(&router, Method::GET, path, String::new());

    let (report_status, report) = get("/api/weak-spots").await;
    let (mistakes_status, mistakes) = get("/api/practice/mistakes").await;

    let too_few = json!({ "state": "too_few", "spots": [] });
    let expected = json!({
        "letters": too_few, "combinations": too_few, "words": too_few, "symbols": too_few,
        "mixed_up": [],
    });
    assert_eq!((report_status, report), (StatusCode::OK, expected));
    assert_eq!(mistakes_status, StatusCode::OK);
    let hands =
        ["all", "left-hand", "right-hand"].map(|id| json!({ "id": id, "mistakes": too_few }));
    assert_eq!(mistakes["numbers"], json!(hands));
}
