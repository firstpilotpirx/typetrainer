//! End-to-end scenarios on the built binary: the world and the runner.

#![forbid(unsafe_code)]

use cucumber::World as _;

/// The state one scenario builds up.
#[derive(Debug, Default, cucumber::World)]
struct E2eWorld {}

#[tokio::main]
async fn main() {
    E2eWorld::cucumber()
        .max_concurrent_scenarios(4)
        .fail_on_skipped()
        .run_and_exit(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features"))
        .await;
}
