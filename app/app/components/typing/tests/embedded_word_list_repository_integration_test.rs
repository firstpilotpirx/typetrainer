//! The built-in words through the running component.

#[cfg(test)]
#[path = "support/call_json.rs"]
mod call_json;

use axum::http::Method;
use call_json::call_json;
use typing::TypingConfig;

#[tokio::test]
async fn a_long_test_of_built_in_words_needs_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let config = TypingConfig {
        words_file: None,
        journal_folder: folder.path().to_owned(),
    };
    let router = config.build().await.unwrap();

    let (_, answer) = call_json(
        &router,
        Method::POST,
        "/api/tests",
        r#"{"seconds":120}"#.to_owned(),
    )
    .await;

    assert_eq!(answer["words"].as_array().unwrap().len(), 600);
}
