//! End-to-end scenarios on the built binary: the world and the runner.

#![forbid(unsafe_code)]

#[cfg(test)]
mod steps;
#[cfg(test)]
mod support;

use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;

use cucumber::World as _;
use cucumber::gherkin::Rule;
use serde_json::Value;
use support::answer::Answer;
use support::ended::Ended;
use support::permanent_run::PermanentRun;
use support::start::Start;
use tempfile::TempDir;
use tokio::net::TcpStream;

/// The permanent run needs the service manager of macOS.
const MACOS: &str = "macos";

/// The state one scenario builds up. The trainers it started end with it.
#[derive(Debug, Default, cucumber::World)]
struct E2eWorld {
    /// The permanent run; it stops before the home folder goes.
    permanent_run: Option<PermanentRun>,
    /// The home folder of the user.
    home: Option<TempDir>,
    /// The port the settings name.
    port: u16,
    /// Where the settings say the journal is.
    journal_folder: Option<PathBuf>,
    /// Every start of the trainer, the last one at the end.
    starts: Vec<Start>,
    /// Every command that ended by itself, the last one at the end.
    commands: Vec<Ended>,
    /// The other program at the port.
    other_program: Option<TcpListener>,
    /// A connection the browser keeps open.
    browser: Option<TcpStream>,
    /// Where the other device looks for the page.
    device_address: Option<SocketAddr>,
    /// The last answer of the trainer; nothing when it gave none.
    answer: Option<Answer>,
    /// The id of the typed test.
    test: String,
    /// What the trainer answered about results, once for each time it was asked.
    results: Vec<Value>,
}

/// Whether this system can run the scenarios of a rule.
fn is_for_this_system(rule: Option<&Rule>) -> bool {
    cfg!(target_os = "macos") || !rule.is_some_and(|rule| rule.tags.iter().any(|tag| tag == MACOS))
}

#[tokio::main]
async fn main() {
    E2eWorld::cucumber()
        .max_concurrent_scenarios(4)
        .fail_on_skipped()
        .filter_run_and_exit(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features"),
            |_, rule, _| is_for_this_system(rule),
        )
        .await;
}
