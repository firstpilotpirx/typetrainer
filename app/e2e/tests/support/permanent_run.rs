//! A permanent run of its own beside the one of the user: another job and another home folder.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use tokio::time::{sleep, timeout};

use super::answer::get;
use super::ended::{Ended, program};
use crate::E2eWorld;

const NAME_VARIABLE: &str = "TYPETRAINER_SERVICE_NAME";
/// The system starts a crashed program again within 10 seconds.
const BACK_IN: Duration = Duration::from_secs(30);
const NEXT_LOOK: Duration = Duration::from_millis(200);

/// A job of the system; dropping it unloads the job, after a failed scenario too.
#[derive(Debug)]
pub(crate) struct PermanentRun {
    name: String,
    /// The process that ran before the last action of the user.
    pub(crate) before: Option<u32>,
}

impl PermanentRun {
    /// The name comes from the temporary folder, so no other run has it.
    fn of(home: &Path) -> Self {
        let own = home.file_name().unwrap().to_str().unwrap();
        Self {
            name: format!("typetrainer-test{}", own.replace('.', "-")),
            before: None,
        }
    }

    /// What the system knows about the job; nothing when it is not loaded.
    fn state(&self) -> Option<String> {
        let answer = launchctl(&["list", &self.name]);
        let text = String::from_utf8(answer.stdout).unwrap();
        answer.status.success().then_some(text)
    }

    pub(crate) fn is_loaded(&self) -> bool {
        self.state().is_some()
    }

    /// The process that runs now.
    pub(crate) fn process(&self) -> Option<u32> {
        let state = self.state()?;
        let line = state.lines().find(|line| line.contains("\"PID\""))?;
        line.rsplit_once("= ")?.1.trim_end_matches(';').parse().ok()
    }

    /// Kills the process as a crash does.
    pub(crate) fn crash(&self) {
        let process = self.process().unwrap().to_string();
        let sent = Command::new("kill").args(["-KILL", &process]).status();
        assert!(sent.unwrap().success());
    }

    /// Waits until another process runs than before.
    async fn is_back(&self) {
        while self.process().is_none_or(|now| Some(now) == self.before) {
            sleep(NEXT_LOOK).await;
        }
    }
}

impl Drop for PermanentRun {
    fn drop(&mut self) {
        // WHY: A job that is not loaded needs nothing; the system says so, which changes nothing.
        launchctl(&["remove", &self.name]);
    }
}

fn launchctl(arguments: &[&str]) -> std::process::Output {
    Command::new("launchctl").args(arguments).output().unwrap()
}

impl E2eWorld {
    /// The permanent run of this user.
    pub(crate) fn permanent_run(&mut self) -> &mut PermanentRun {
        let home = self.home().to_path_buf();
        self.permanent_run
            .get_or_insert_with(|| PermanentRun::of(&home))
    }

    /// Runs a command of the permanent run, and keeps which process ran before it.
    pub(crate) async fn service(&mut self, command: &str) {
        let run = self.permanent_run();
        run.before = run.process();
        let name = run.name.clone();
        let mut call = program(self.home(), "service", &[command]);
        call.env(NAME_VARIABLE, name);
        self.commands.push(Ended::of_call(call).await);
    }

    /// Fails unless the last command worked; gives what it printed.
    pub(crate) fn printed(&self) -> &str {
        let command = self.commands.last().expect("a command");
        assert_eq!(command.code, Some(0), "{}", command.errors);
        &command.printed
    }

    /// The line about a permanent run of the built program.
    pub(crate) async fn always_runs(&mut self) -> String {
        let version = Ended::of(self.home(), "--version", &[]).await.printed;
        let (version, address) = (version.trim_end(), self.address());
        format!("✓ {version} always runs: http://{address}\n")
    }

    /// Waits until another process than before answers at the link.
    pub(crate) async fn wait_for_another_process(&mut self) {
        let address = self.address();
        let run = self.permanent_run();
        timeout(BACK_IN, async {
            run.is_back().await;
            while get(address, "/").await.is_err() {
                sleep(NEXT_LOOK).await;
            }
        })
        .await
        .expect("the trainer is back in time");
    }
}
