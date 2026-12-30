//! The built-in words through the running component.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;

use axum::http::Method;
use built_in_trainer::{built_in_trainer, call_json};

#[tokio::test]
async fn a_long_test_of_built_in_words_needs_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;
    let body = r#"{"seconds":120}"#.to_owned();

    let (_, answer) = call_json(&router, Method::POST, "/api/tests", body).await;

    assert_eq!(answer["words"].as_array().unwrap().len(), 600);
}
