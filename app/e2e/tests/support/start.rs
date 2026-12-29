//! One start of the built program.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, BufReader};
use tokio::process::{Child, Command};
use tokio::time::timeout;

const PATIENCE: Duration = Duration::from_secs(20);
/// The last line of a start that keeps running.
const RUNNING: &str = "Ctrl+C";

/// A trainer that runs, or one that ended at once.
#[derive(Debug)]
pub(crate) struct Start {
    /// The running program; it is killed when the scenario ends.
    child: Option<Child>,
    /// What it printed for the user.
    pub(crate) printed: String,
    /// What it printed about errors, when it ended.
    pub(crate) errors: String,
    /// How it ended.
    pub(crate) code: Option<i32>,
}

impl Start {
    /// Starts the trainer and waits until it runs or ends.
    pub(crate) async fn of(home: &Path, arguments: &[&str]) -> Self {
        let program = std::env::var_os("SUT_BIN").expect("SUT_BIN names the built program");
        let mut child = Command::new(program)
            .arg("serve")
            .args(arguments)
            .env_clear()
            .env("HOME", home)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let (printed, runs) = timeout(PATIENCE, printed(&mut child))
            .await
            .expect("the trainer starts or ends in time");
        let mut start = Self {
            child: Some(child),
            printed,
            errors: String::new(),
            code: None,
        };
        if !runs {
            start.end().await;
        }
        start
    }

    /// Presses Ctrl+C and waits for the end.
    pub(crate) async fn interrupt(&mut self) {
        let child = self.child.as_ref().expect("a running trainer");
        let id = child.id().expect("a running trainer").to_string();
        let sent = Command::new("kill").args(["-INT", &id]).status().await;
        assert!(sent.unwrap().success());
        self.end().await;
    }

    async fn end(&mut self) {
        let mut child = self.child.take().expect("a trainer");
        let status = timeout(PATIENCE, child.wait()).await;
        self.code = status.expect("the trainer ends in time").unwrap().code();
        let mut errors = child.stderr.take().unwrap();
        errors.read_to_string(&mut self.errors).await.unwrap();
    }
}

/// The lines up to the one of a running trainer, or all of them when it ended.
async fn printed(child: &mut Child) -> (String, bool) {
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut printed = String::new();
    while let Some(line) = lines.next_line().await.unwrap() {
        printed.push_str(&line);
        printed.push('\n');
        if line.contains(RUNNING) {
            return (printed, true);
        }
    }
    (printed, false)
}
