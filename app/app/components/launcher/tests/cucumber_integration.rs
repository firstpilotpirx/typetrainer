//! Slice and component scenarios: the world and the runner.

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/fake_computer.rs"]
mod fake_computer;
#[cfg(test)]
mod steps;

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use cucumber::World as _;
use fake_computer::FakeComputer;
use tempfile::TempDir;

/// The state one scenario builds up.
#[derive(Debug, Default, cucumber::World)]
struct LauncherWorld {
    trainer: Option<Router>,
    answers: Vec<StatusCode>,
    home: Option<TempDir>,
    fault_line: usize,
    exit_code: Option<u8>,
    printed: String,
    computer: Arc<FakeComputer>,
}

#[tokio::main]
async fn main() {
    LauncherWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features"))
        .await;
}
