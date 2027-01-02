//! A command of the built program that ends by itself.

use std::path::Path;
use std::process::Stdio;

use tokio::process::Command;
use tokio::time::timeout;

use super::start::PATIENCE;

/// What a command printed and how it ended.
#[derive(Debug)]
pub(crate) struct Ended {
    pub(crate) printed: String,
    pub(crate) errors: String,
    pub(crate) code: Option<i32>,
}

impl Ended {
    /// Runs a command of the program for the user of this home folder.
    pub(crate) async fn of(home: &Path, command: &str, arguments: &[&str]) -> Self {
        Self::of_call(program(home, command, arguments)).await
    }

    /// Runs a prepared call of the program.
    pub(super) async fn of_call(mut call: Command) -> Self {
        let output = timeout(PATIENCE, call.output())
            .await
            .expect("the command ends in time")
            .unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        Self {
            printed: text(output.stdout),
            errors: text(output.stderr),
            code: output.status.code(),
        }
    }
}

/// The built program as this user calls it, with nothing else of this computer.
pub(super) fn program(home: &Path, command: &str, arguments: &[&str]) -> Command {
    let program = std::env::var_os("SUT_BIN").expect("SUT_BIN names the built program");
    let mut call = Command::new(program);
    call.arg(command)
        .args(arguments)
        .env_clear()
        .env("HOME", home)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    call
}
