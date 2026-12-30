//! The file of the choices made on the page: its rights, its text and what it survives.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;
#[cfg(test)]
#[path = "support/call_json.rs"]
mod call_json;

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use axum::http::{Method, StatusCode};
use built_in_trainer::built_in_trainer as trainer;
use call_json::call_json;
use serde_json::{Value, json};

const FILE: &str = "page-settings.yaml";
const ON: &str = "enter_at_line_end: true\n";

#[cfg(test)]
async fn keep(folder: &Path, on: bool) -> StatusCode {
    let body = json!({ "enter_at_line_end": on }).to_string();
    let router = trainer(folder).await;
    call_json(&router, Method::PUT, "/api/page-settings", body)
        .await
        .0
}

/// What a trainer that was started again knows.
#[cfg(test)]
async fn kept(folder: &Path) -> Value {
    let router = trainer(folder).await;
    let body = String::new();
    let (status, answer) = call_json(&router, Method::GET, "/api/page-settings", body).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer["enter_at_line_end"].clone()
}

/// The names of the files in the folder.
#[cfg(test)]
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn the_last_choice_is_kept_in_a_file_only_for_the_user() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join(FILE);
    std::fs::write(&file, "enter_at_line_end: false\n").unwrap();
    std::fs::set_permissions(&file, Permissions::from_mode(0o644)).unwrap();

    assert_eq!(keep(folder.path(), true).await, StatusCode::NO_CONTENT);

    let rights = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
    assert_eq!(rights, 0o600);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), ON);
    assert_eq!(kept(folder.path()).await, json!(true));
    assert_eq!(keep(folder.path(), false).await, StatusCode::NO_CONTENT);
    assert_eq!(kept(folder.path()).await, json!(false));
    assert_eq!(names(folder.path()), ["journal.jsonl", FILE]);
}

#[tokio::test]
async fn a_missing_file_means_off_and_is_not_made() {
    let folder = tempfile::tempdir().unwrap();

    assert_eq!(kept(folder.path()).await, json!(false));
    assert_eq!(names(folder.path()), ["journal.jsonl"]);
}

#[tokio::test]
async fn a_damaged_file_means_off_until_the_next_choice() {
    for text in [
        b"\xff\xfe".as_slice(),
        b"",
        b"enter_at_line_end: [true",
        b"enter_at_line_end: later",
        b"enter_at_line_end: true\ncolour: red\n",
    ] {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join(FILE), text).unwrap();

        assert_eq!(kept(folder.path()).await, json!(false), "{text:?}");
        assert_eq!(keep(folder.path(), true).await, StatusCode::NO_CONTENT);
        assert_eq!(kept(folder.path()).await, json!(true), "{text:?}");
    }
}

/// A folder stands where the file should be: it can be neither read nor replaced.
#[tokio::test]
async fn a_choice_that_cannot_be_written_leaves_no_trace() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join(FILE)).unwrap();

    let status = keep(folder.path(), true).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(kept(folder.path()).await, json!(false));
    assert_eq!(names(folder.path()), ["journal.jsonl", FILE]);
}
