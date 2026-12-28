//! Random numbers of the operating system through the running component.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;
#[cfg(test)]
#[path = "support/call_json.rs"]
mod call_json;

use axum::http::Method;

#[tokio::test]
async fn two_tests_have_other_ids_and_words() {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer::built_in_trainer(folder.path()).await;
    let new_test = async || {
        let body = r#"{"seconds":60}"#.to_owned();
        let (_, test) = call_json::call_json(&router, Method::POST, "/api/tests", body).await;
        test
    };

    let first = new_test().await;
    let second = new_test().await;

    assert_ne!(first["id"], second["id"]);
    assert_ne!(first["words"], second["words"]);
}
