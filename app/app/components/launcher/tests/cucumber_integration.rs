//! Slice and component scenarios: the world and the runner.

#![forbid(unsafe_code)]

#[cfg(test)]
mod steps;

use axum::Router;
use axum::http::StatusCode;
use cucumber::World as _;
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
}

#[tokio::main]
async fn main() {
    LauncherWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features"))
        .await;
}
