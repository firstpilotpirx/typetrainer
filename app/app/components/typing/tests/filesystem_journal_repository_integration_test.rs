//! The journal file: its rights, its lines and what it survives.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;
#[cfg(test)]
#[path = "support/file_rights.rs"]
mod file_rights;

use axum::Router;
use axum::http::{Method, StatusCode};
use built_in_trainer::{built_in_trainer as trainer, call_json};
use file_rights::{rights, set_rights};

const TEST: &str = "/api/tests/000000000000000000000000000000aa";
const FIRST_KEYS: &str = r#"{
    "start": {"seconds":60,"words":["their"],"started_at":"2026-01-31T09:30:00+01:00"},
    "keys": [{"seq":0,"kind":"press","at_ms":0,"expected":"t","typed":"r","word":0,"position":0,"correction":false}]
}"#;
const STARTED_LINE: &str = r#"{"type":"test_started","v":1,"test":"000000000000000000000000000000aa","mode":"normal","seconds":60,"started_at":"2026-01-31T09:30:00+01:00","words":["their"]}"#;
const KEY_LINE: &str = r#"{"type":"key","v":1,"test":"000000000000000000000000000000aa","seq":0,"kind":"press","at_ms":0,"expected":"t","typed":"r","word":0,"position":0,"correction":false}"#;
const FINISHED_LINE: &str = r#"{"type":"test_finished","v":1,"test":"000000000000000000000000000000aa","ended":"stopped","elapsed_ms":700}"#;

#[cfg(test)]
async fn send_first_keys(router: &Router) -> StatusCode {
    let path = format!("{TEST}/keys");
    call_json(router, Method::POST, &path, FIRST_KEYS.to_owned())
        .await
        .0
}

#[cfg(test)]
async fn results_status(router: &Router) -> StatusCode {
    let path = format!("{TEST}/results");
    call_json(router, Method::GET, &path, String::new()).await.0
}

#[tokio::test]
async fn a_new_journal_is_only_for_the_user() {
    let parent = tempfile::tempdir().unwrap();
    let folder = parent.path().join("new/journal");

    let _router = trainer(&folder).await;

    assert_eq!(rights(&folder), 0o700);
    assert_eq!(rights(&folder.join("journal.jsonl")), 0o600);
}

#[tokio::test]
async fn an_open_journal_is_closed_to_others_and_its_folder_is_left() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("journal.jsonl");
    std::fs::write(&file, "").unwrap();
    set_rights(&file, 0o644);
    set_rights(folder.path(), 0o755);

    let _router = trainer(folder.path()).await;

    assert_eq!(rights(&file), 0o600);
    assert_eq!(rights(folder.path()), 0o755);
}

#[tokio::test]
async fn every_fact_is_one_line() {
    let folder = tempfile::tempdir().unwrap();
    let router = trainer(folder.path()).await;

    assert_eq!(send_first_keys(&router).await, StatusCode::NO_CONTENT);
    let end = r#"{"ended":"stopped","elapsed_ms":700}"#.to_owned();
    call_json(&router, Method::POST, &format!("{TEST}/finish"), end).await;

    let text = std::fs::read_to_string(folder.path().join("journal.jsonl")).unwrap();
    assert_eq!(
        text,
        format!("{STARTED_LINE}\n{KEY_LINE}\n{FINISHED_LINE}\n")
    );
}

/// Practice of a trainer that was started again: only the page still knows the choice.
#[tokio::test]
async fn practice_is_named_on_the_first_line() {
    let folder = tempfile::tempdir().unwrap();
    let router = trainer(folder.path()).await;
    let practice = r#""practice":{"what":"words","group":"long","chosen":[],"capitals":true}"#;
    let body = FIRST_KEYS.replace("\"seconds\":60", &format!("\"seconds\":60,{practice}"));

    let sent = call_json(&router, Method::POST, &format!("{TEST}/keys"), body).await;

    assert_eq!(sent.0, StatusCode::NO_CONTENT, "{}", sent.1);
    let text = std::fs::read_to_string(folder.path().join("journal.jsonl")).unwrap();
    let named = format!("\"mode\":\"practice\",{practice}");
    let started = STARTED_LINE.replace("\"mode\":\"normal\"", &named);
    assert_eq!(text, format!("{started}\n{KEY_LINE}\n"));
}

#[tokio::test]
async fn practice_of_mistakes_names_its_steps_and_every_added_line() {
    let folder = tempfile::tempdir().unwrap();
    let router = trainer(folder.path()).await;
    let steps = r#""steps":{"spots":[{"what":"letters","name":"t"}],"lines":[{"what":"letters","name":"t","step":"keys","words":["their"]}]}"#;
    let body = FIRST_KEYS.replace("\"seconds\":60", &format!("\"seconds\":60,{steps}"));

    call_json(&router, Method::POST, &format!("{TEST}/keys"), body).await;
    let have = r#"{"have":1}"#.to_owned();
    let (status, added) = call_json(&router, Method::POST, &format!("{TEST}/lines"), have).await;

    assert_eq!(status, StatusCode::OK, "{added}");
    let text = std::fs::read_to_string(folder.path().join("journal.jsonl")).unwrap();
    let named = format!("\"mode\":\"practice\",{steps}");
    let started = STARTED_LINE.replace("\"mode\":\"normal\"", &named);
    let words = &added["line"]["words"];
    let line = format!(
        r#"{{"type":"line_added","v":1,"test":"000000000000000000000000000000aa","what":"letters","name":"t","step":"keys","words":{words}}}"#
    );
    assert_eq!(text, format!("{started}\n{KEY_LINE}\n{line}\n"));
}

#[tokio::test]
async fn lines_that_cannot_be_read_are_skipped() {
    let folder = tempfile::tempdir().unwrap();
    let mut text = format!("{STARTED_LINE}\n{KEY_LINE}\n").into_bytes();
    text.extend(b"\xff\xfe\n\nno json\n");
    text.extend(KEY_LINE.replace("\"v\":1", "\"v\":2").as_bytes());
    text.extend(format!("\n{}\n", KEY_LINE.replace("\"r\"", "\"Enter\"")).as_bytes());
    text.extend(FINISHED_LINE.as_bytes());
    std::fs::write(folder.path().join("journal.jsonl"), text).unwrap();

    let router = trainer(folder.path()).await;

    assert_eq!(results_status(&router).await, StatusCode::OK);
}

#[tokio::test]
async fn keys_wait_until_the_journal_can_be_written_again() {
    let parent = tempfile::tempdir().unwrap();
    let folder = parent.path().join("journal");
    let away = parent.path().join("away");
    let router = trainer(&folder).await;

    std::fs::rename(&folder, &away).unwrap();
    let refused = send_first_keys(&router).await;
    std::fs::rename(&away, &folder).unwrap();
    let taken = send_first_keys(&router).await;

    assert_eq!(refused, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(taken, StatusCode::NO_CONTENT);
    let text = std::fs::read_to_string(folder.join("journal.jsonl")).unwrap();
    assert_eq!(text, format!("{STARTED_LINE}\n{KEY_LINE}\n"));
}
