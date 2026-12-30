//! The statistics read the journal file and leave no trace.

#[cfg(test)]
#[path = "support/built_in_trainer.rs"]
mod built_in_trainer;
#[cfg(test)]
#[path = "support/file_rights.rs"]
mod file_rights;

use std::path::Path;

use axum::Router;
use axum::http::{Method, StatusCode};
use built_in_trainer::{built_in_trainer as trainer, call_json};
use file_rights::{rights, set_rights};
use serde_json::Value;

const ALL_TIME: &str = "/api/statistics?period=all&of=tests";
/// A test, a key held down and released, a line that was cut and no line break at the end.
const JOURNAL: &str = r#"{"type":"test_started","v":1,"test":"000000000000000000000000000000aa","mode":"normal","seconds":60,"started_at":"2026-01-31T09:30:00+01:00","words":["their"]}
{"type":"key","v":1,"test":"000000000000000000000000000000aa","seq":0,"kind":"press","at_ms":0,"expected":"t","typed":"t","word":0,"position":0,"correction":false}
{"type":"key","v":1,"test":"000000000000000000000000000000aa","seq":1,"kind":"release","at_ms":20,"expected":"t","typed":"t","word":0,"position":0,"correction":false}
{"type":"test_finished","v":1,"test":"000000000000000000000000000000aa","ended":"time","elapsed_ms":60000}
{"type":"test_sta"#;

#[cfg(test)]
async fn ask(router: &Router) -> (StatusCode, Value) {
    call_json(router, Method::GET, ALL_TIME, String::new()).await
}

/// A trainer whose folder is gone since its start.
#[cfg(test)]
async fn trainer_without(folder: &Path) -> Router {
    let router = trainer(folder).await;
    std::fs::remove_dir_all(folder).unwrap();
    router
}

#[tokio::test]
async fn a_missing_journal_is_an_empty_history_and_is_not_made() {
    let parent = tempfile::tempdir().unwrap();
    let folder = parent.path().join("journal");
    let router = trainer_without(&folder).await;

    let without_folder = ask(&router).await;
    let folder_after = folder.exists();
    std::fs::create_dir(&folder).unwrap();
    let without_file = ask(&router).await;

    assert_eq!(without_folder.0, StatusCode::OK, "{}", without_folder.1);
    assert_eq!(without_folder.1["tests"], 0);
    assert_eq!(without_file, without_folder);
    assert!(!folder_after);
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}

#[tokio::test]
async fn a_journal_keeps_its_content_and_rights() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("journal.jsonl");
    let router = trainer(folder.path()).await;
    std::fs::write(&file, JOURNAL).unwrap();

    for mode in [0o644, 0o444] {
        set_rights(&file, mode);

        let (status, answer) = ask(&router).await;

        assert_eq!(status, StatusCode::OK, "{answer}");
        assert_eq!(answer["tests"], 1);
        assert_eq!(answer["now"]["speed"], 0.2);
        assert_eq!(rights(&file), mode);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), JOURNAL);
    }
}

#[tokio::test]
async fn a_journal_that_cannot_be_read_is_told() {
    let parent = tempfile::tempdir().unwrap();
    let folder = parent.path().join("journal");
    let router = trainer_without(&folder).await;
    std::fs::create_dir_all(folder.join("journal.jsonl")).unwrap();

    let (status, answer) = ask(&router).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    let message = answer["message"].as_str().unwrap();
    assert!(message.contains("cannot be used"), "{message}");
}
