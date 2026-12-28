//! Slice and component scenarios: the world and the runner.

#![forbid(unsafe_code)]

use cucumber::World as _;

/// The state one scenario builds up.
#[derive(Debug, Default, cucumber::World)]
struct LauncherWorld {}

#[tokio::main]
async fn main() {
    LauncherWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features"))
        .await;
}
