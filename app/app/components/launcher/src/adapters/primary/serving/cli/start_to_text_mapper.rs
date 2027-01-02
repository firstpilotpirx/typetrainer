//! Tells the user how a start went.

use std::path::{Path, PathBuf};

use super::path_to_text_mapper::short_path;
use super::terminal_style_config::TerminalStyleConfig;
use crate::core::domain::device_access_enum::DeviceAccessEnum;
use crate::core::domain::page_link_value_object::PageLinkValueObject;
use crate::core::domain::trainer_name::{RUNNING, TRAINER_NAME};

/// Prints the links of a start, or why it failed; every text ends its last line.
#[derive(Debug)]
pub(crate) struct StartToTextMapper {
    home: PathBuf,
    style: TerminalStyleConfig,
}

impl StartToTextMapper {
    pub(crate) const fn new(home: PathBuf, style: TerminalStyleConfig) -> Self {
        Self { home, style }
    }

    /// The trainer runs and stays in the foreground.
    pub(crate) fn running(
        &self,
        version: &str,
        link: &PageLinkValueObject,
        devices: &DeviceAccessEnum,
    ) -> String {
        let style = self.style;
        let own = style.path(&link.to_string());
        let started = style.success(&format!("{TRAINER_NAME} {version} {RUNNING} {own}"));
        let devices = match devices {
            DeviceAccessEnum::Closed => String::new(),
            DeviceAccessEnum::Open(link) => {
                format!("On other devices: {}\n", style.path(&link.to_string()))
            }
            DeviceAccessEnum::NoNetwork => {
                "Other devices cannot open the page: this computer is in no network\n".to_owned()
            }
        };
        let stop = style.detail("Press Ctrl+C to stop");
        format!("{started}\n{devices}{stop}\n")
    }

    /// Another start runs the trainer already.
    pub(crate) fn reused(&self, link: &PageLinkValueObject) -> String {
        let link = self.style.path(&link.to_string());
        format!("{}\n", self.style.info(&format!("already running: {link}")))
    }

    /// Another program holds the port the settings name.
    pub(crate) fn port_taken(&self, port: u16, settings_file: &Path) -> String {
        let free = port.checked_add(1).unwrap_or(port - 1);
        let file = short_path(&self.home, settings_file);
        let hint = format!("Set another one, such as port: {free}, in {file}");
        format!(
            "{}{}\n",
            self.failed(&format!("port {port} is used by another program")),
            self.style.detail(&hint)
        )
    }

    /// Any other reason that stops the start.
    pub(crate) fn failed(&self, reason: &str) -> String {
        format!("{}\n", self.style.failure(reason))
    }
}

#[cfg(test)]
#[path = "start_to_text_mapper_test.rs"]
mod start_to_text_mapper_test;
