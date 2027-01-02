//! Tells the user how the permanent run is.

use std::path::PathBuf;

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::adapters::primary::serving::cli::start_to_text_mapper::StartToTextMapper;
use crate::adapters::primary::serving::cli::terminal_style_config::TerminalStyleConfig;
use crate::core::application::permanent_run_error::PermanentRunError;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;
use crate::core::domain::page_link_value_object::PageLinkValueObject;
use crate::core::domain::trainer_name::TRAINER_NAME;

const TIME: &str = "%Y-%m-%d %H:%M";
/// The mark a failed start prints before its reason.
const FAILURE_MARK: &str = "✗ ";

/// Prints the texts of `typetrainer service`; every text ends its last line.
#[derive(Debug)]
pub(crate) struct PermanentRunToTextMapper {
    pub(crate) starts: StartToTextMapper,
    pub(crate) style: TerminalStyleConfig,
    /// The address of this computer.
    pub(crate) address: String,
    pub(crate) settings_file: PathBuf,
    pub(crate) zone: TimeZone,
}

impl PermanentRunToTextMapper {
    /// The permanent run was turned on.
    pub(crate) fn turned_on(&self, version: &str, port: u16) -> String {
        let more = "It starts by itself after a login. Turn it off: typetrainer service off";
        format!(
            "{}{}\n",
            self.running(version, port),
            self.style.detail(more)
        )
    }

    /// The permanent run was turned off.
    pub(crate) fn turned_off(&self) -> String {
        let text = self.style.success("the trainer no longer runs by itself");
        format!("{text}\n")
    }

    /// The version that runs all the time, and its link.
    pub(crate) fn running(&self, version: &str, port: u16) -> String {
        let text = format!("{TRAINER_NAME} {version} always runs: {}", self.link(port));
        format!("{}\n", self.style.success(&text))
    }

    /// Nothing runs by itself.
    pub(crate) fn off(&self) -> String {
        format!(
            "{}\n{}\n",
            self.style.info("the trainer does not run by itself"),
            self.style.detail("Turn it on: typetrainer service on")
        )
    }

    /// The update waits while the user types.
    pub(crate) fn waiting(&self) -> String {
        let text = "a test is under way: the update waits for its end";
        format!("{}\n", self.style.info(text))
    }

    /// The trainer should run, but is not there.
    pub(crate) fn silent(&self, port: u16, last_lines: &[String]) -> String {
        let text = format!(
            "{TRAINER_NAME} always runs, but does not answer: {}",
            self.link(port)
        );
        format!("{}{}", self.starts.failed(&text), self.lines(last_lines))
    }

    /// The last update did not work.
    pub(crate) fn failed_update(&self, failed: &FailedUpdateValueObject) -> String {
        let text = format!(
            "the update to {} failed on {}",
            failed.version,
            self.local(failed.time)
        );
        format!(
            "{}\n{}",
            self.style.warning(&text),
            self.lines(&failed.reason)
        )
    }

    /// A command for this version failed.
    pub(crate) fn error(&self, version: &str, error: &PermanentRunError) -> String {
        match error {
            PermanentRunError::NeedsMacos | PermanentRunError::Refused(_) => {
                self.starts.failed(&error.to_string())
            }
            PermanentRunError::TrainerRuns { port } => {
                let text = format!("a trainer started by hand runs: {}", self.link(*port));
                let hint = "Stop it first, then run typetrainer service on again";
                format!("{}{}\n", self.starts.failed(&text), self.style.detail(hint))
            }
            PermanentRunError::PortTaken { port } => {
                self.starts.port_taken(*port, &self.settings_file)
            }
            PermanentRunError::NotStarted { last_lines } => {
                self.not_started(version, "", last_lines)
            }
            PermanentRunError::TakenBack {
                previous,
                last_lines,
            } => {
                let now = previous.as_ref().map_or_else(
                    || "; the previous version does not answer either".to_owned(),
                    |previous| format!("; {previous} runs again"),
                );
                self.not_started(version, &now, last_lines)
            }
        }
    }

    fn not_started(&self, version: &str, now: &str, last_lines: &[String]) -> String {
        let text = format!("{TRAINER_NAME} {version} did not start{now}");
        format!("{}{}", self.starts.failed(&text), self.lines(last_lines))
    }

    /// What the trainer wrote, under the text it belongs to.
    fn lines(&self, lines: &[String]) -> String {
        lines
            .iter()
            .map(|line| line.strip_prefix(FAILURE_MARK).unwrap_or(line))
            .flat_map(|line| [self.style.detail(&format!("  {line}")), "\n".to_owned()])
            .collect()
    }

    fn link(&self, port: u16) -> String {
        let link = PageLinkValueObject::of(&self.address, port);
        self.style.path(&link.to_string())
    }

    fn local(&self, time: Timestamp) -> String {
        time.to_zoned_datetime(self.zone.clone())
            .strftime(TIME)
            .to_string()
    }
}

#[cfg(test)]
#[path = "permanent_run_to_text_mapper_test.rs"]
mod permanent_run_to_text_mapper_test;
