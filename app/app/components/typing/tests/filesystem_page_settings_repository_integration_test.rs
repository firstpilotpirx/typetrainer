//! The file of the choices made on the page: its rights, its text and what it survives.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;
#[cfg(test)]
#[path = "support/file_rights.rs"]
mod file_rights;

use std::path::Path;

use axum::http::{Method, StatusCode};
use built_in_trainer::{built_in_trainer as trainer, call_json};
use file_rights::{rights, set_rights};
use serde_json::{Value, json};

const ADDRESS: &str = "/api/page-settings";
const ROUNDS: usize = 20;
const FILE: &str = "page-settings.yaml";
const ON: &str = "\
enter_at_line_end: true
keyboard: standard
layout: qwerty
keyboard_in_lessons: false
keyboard_in_tests: false
";

#[cfg(test)]
async fn keep(folder: &Path, on: bool) -> StatusCode {
    change(&trainer(folder).await, &json!({ "enter_at_line_end": on })).await
}

#[cfg(test)]
async fn change(router: &axum::Router, change: &Value) -> StatusCode {
    call_json(router, Method::PUT, ADDRESS, change.to_string())
        .await
        .0
}

/// As `change`, for a call that runs beside others.
#[cfg(test)]
async fn change_apart(router: axum::Router, choice: Value) -> StatusCode {
    change(&router, &choice).await
}

/// What a trainer that was started again knows.
#[cfg(test)]
async fn all_kept(folder: &Path) -> Value {
    let router = trainer(folder).await;
    let body = String::new();
    let (status, answer) = call_json(&router, Method::GET, ADDRESS, body).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

/// A folder whose file of choices holds this text.
#[cfg(test)]
fn folder_with(text: &[u8]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join(FILE), text).unwrap();
    folder
}

/// Whether a trainer that was started again asks for Enter.
#[cfg(test)]
async fn kept(folder: &Path) -> Value {
    all_kept(folder).await["enter_at_line_end"].clone()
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
    set_rights(&file, 0o644);

    assert_eq!(keep(folder.path(), true).await, StatusCode::NO_CONTENT);

    assert_eq!(rights(&file), 0o600);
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
        let folder = folder_with(text);

        assert_eq!(kept(folder.path()).await, json!(false), "{text:?}");
        assert_eq!(keep(folder.path(), true).await, StatusCode::NO_CONTENT);
        assert_eq!(kept(folder.path()).await, json!(true), "{text:?}");
    }
}

#[tokio::test]
async fn a_choice_of_a_wrong_type_leaves_the_others() {
    let text =
        "enter_at_line_end: later\nkeyboard: [1]\nlayout: colemak_dh\nkeyboard_in_tests: [1]\n";
    let folder = folder_with(text.as_bytes());

    let expected = json!({
        "enter_at_line_end": false,
        "keyboard": "standard",
        "layout": "colemak_dh",
        "keyboard_in_lessons": false,
        "keyboard_in_tests": false,
    });
    assert_eq!(all_kept(folder.path()).await, expected);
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

/// Many rounds, since a lost choice shows only when the two calls meet.
#[tokio::test(flavor = "multi_thread")]
async fn two_changes_close_together_lose_nothing() {
    for _ in 0..ROUNDS {
        let folder = tempfile::tempdir().unwrap();
        let router = trainer(folder.path()).await;
        let calls = [
            json!({ "enter_at_line_end": true }),
            json!({ "keyboard": "dactyl_4x6" }),
            json!({ "layout": "colemak" }),
            json!({ "keyboard_in_lessons": true }),
            json!({ "keyboard_in_tests": true }),
        ]
        .map(|choice| tokio::spawn(change_apart(router.clone(), choice)));

        for call in calls {
            assert_eq!(call.await.unwrap(), StatusCode::NO_CONTENT);
        }

        let expected = json!({
            "enter_at_line_end": true,
            "keyboard": "dactyl_4x6",
            "layout": "colemak",
            "keyboard_in_lessons": true,
            "keyboard_in_tests": true,
        });
        assert_eq!(all_kept(folder.path()).await, expected);
    }
}
