//! Wiring of the component: its adapters behind its ports.

use std::path::PathBuf;
use std::sync::Arc;

use crate::adapters::primary::serving::cli::load_settings_command::LoadSettingsCommand;
use crate::adapters::primary::serving::cli::settings_error_to_text_mapper::SettingsErrorToTextMapper;
use crate::adapters::primary::serving::cli::terminal_style_config::TerminalStyleConfig;
use crate::adapters::secondary::settings::filesystem::filesystem_settings_repository::FilesystemSettingsRepository;
use crate::core::application::load_settings_use_case::LoadSettingsUseCase;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

const SETTINGS_FILE: &str = ".config/typetrainer/config.yaml";

/// Builds the component for the program.
#[derive(Debug)]
pub struct LauncherConfig {
    home: PathBuf,
    style: TerminalStyleConfig,
}

impl LauncherConfig {
    /// The component for the user with this home folder, its messages plain.
    #[must_use]
    pub const fn new(home: PathBuf) -> Self {
        Self {
            home,
            style: TerminalStyleConfig::new(false),
        }
    }

    /// Colored messages on a terminal, unless `no_color`, `NO_COLOR` or `TERM=dumb` forbids
    /// them; `env` reads an environment variable.
    #[must_use]
    pub fn styled(
        self,
        no_color: bool,
        is_terminal: bool,
        env: impl Fn(&str) -> Option<String>,
    ) -> Self {
        Self {
            style: TerminalStyleConfig::detect(no_color, is_terminal, env),
            ..self
        }
    }

    /// The command that reads the settings of a start.
    #[must_use]
    pub fn load_settings_command(&self) -> LoadSettingsCommand {
        LoadSettingsCommand::new(
            LoadSettingsUseCase::new(
                Arc::new(FilesystemSettingsRepository::new(self.home.clone())),
                self.home.join(SETTINGS_FILE),
                TrainerSettingsValueObject::defaults(&self.home),
            ),
            SettingsErrorToTextMapper::new(self.home.clone(), self.style),
        )
    }
}

#[cfg(test)]
#[path = "launcher_config_test.rs"]
mod launcher_config_test;
