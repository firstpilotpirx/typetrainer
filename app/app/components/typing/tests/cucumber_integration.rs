//! Slice and component scenarios: the world and the runner.

#![forbid(unsafe_code)]

#[cfg(test)]
mod steps;
#[cfg(test)]
mod support;

use std::path::PathBuf;

use axum::Router;
use cucumber::World as _;
use serde_json::Value;
use support::{practice_wish::PracticeWish, typist::Typist};
use tempfile::TempDir;
use typing::StartTypingError;

/// The state one scenario builds up.
#[derive(Debug, Default, cucumber::World)]
struct TypingWorld {
    /// The words of the list the settings name or the scenario describes.
    list: Vec<String>,
    /// The words typed in the last tests.
    recent: Vec<String>,
    /// Where the settings say the word list is.
    words_file: Option<PathBuf>,
    /// The folder of the files of this scenario.
    folder: Option<TempDir>,
    /// What the start of the trainer gave.
    started: Option<Result<Router, StartTypingError>>,
    /// The words of the new test.
    test: Vec<String>,
    /// The id of the new test.
    id: String,
    /// The user at the keyboard.
    typist: Typist,
    /// The practice the user chose.
    practice: PracticeWish,
    /// The results of the test.
    results: Value,
    /// The id and the results of an earlier test.
    first_test: (String, Value),
    /// What the journal held after that test.
    journal_before: Vec<u8>,
}

/// Where the settings say the journal is.
#[cfg(test)]
fn journal_folder(world: &mut TypingWorld) -> PathBuf {
    let folder = world
        .folder
        .get_or_insert_with(|| tempfile::tempdir().unwrap());
    folder.path().join("journal")
}

#[tokio::main]
async fn main() {
    TypingWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features"))
        .await;
}
