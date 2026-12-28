//! Tells the user what is wrong with the settings.

use std::path::{Path, PathBuf};

use super::terminal_style_config::TerminalStyleConfig;
use crate::core::application::settings_error::SettingsError;
use crate::core::domain::setting_name_enum::SettingNameEnum;
use crate::core::domain::source_place_value_object::SourcePlaceValueObject;

/// Prints a refused settings file: the file and line, the fault marked, the reason and a hint.
#[derive(Debug)]
pub(crate) struct SettingsErrorToTextMapper {
    home: PathBuf,
    style: TerminalStyleConfig,
}

impl SettingsErrorToTextMapper {
    pub(crate) const fn new(home: PathBuf, style: TerminalStyleConfig) -> Self {
        Self { home, style }
    }

    /// The lines to print, the last one ended too.
    pub(crate) fn text(&self, error: &SettingsError) -> String {
        match error {
            SettingsError::Missing { file } => self.short(
                &format!("the settings file {} does not exist", self.shown(file)),
                "name an existing file, or start without --config",
            ),
            SettingsError::Unreadable { file, reason } => self.short(
                &format!("cannot read {}: {reason}", self.shown(file)),
                "the settings file must be a text file you may read",
            ),
            SettingsError::Broken {
                file,
                place,
                reason,
            } => self.report(
                file,
                place,
                reason,
                "write one setting a line, for example port: 4747",
            ),
            SettingsError::Unknown { file, place, name } => {
                let known = SettingNameEnum::ALL.map(SettingNameEnum::name).join(", ");
                let reason = format!("unknown setting {name}");
                self.report(file, place, &reason, &format!("known settings: {known}"))
            }
            SettingsError::Wrong {
                file,
                place,
                setting,
            } => {
                let hint = format!("for example {}: {}", setting.name(), setting.example());
                self.report(file, place, setting.allowed(), &hint)
            }
        }
    }

    fn short(&self, reason: &str, hint: &str) -> String {
        format!("{}\n{}\n", self.style.failure(reason), self.hint(hint))
    }

    fn report(
        &self,
        file: &Path,
        place: &SourcePlaceValueObject,
        reason: &str,
        hint: &str,
    ) -> String {
        let style = self.style;
        let number = place.line.to_string();
        let gutter = " ".repeat(number.len());
        let (before, fault, after) = place.parts();
        let marks = format!("{} {reason}", "^".repeat(place.length));
        // A tab would move the marks away from the fault.
        let (before, after) = (before.replace('\t', " "), after.replace('\t', " "));
        let title = style.path(&format!("{}:{number}", self.shown(file)));
        [
            style.failure(&title),
            format!(
                "{}{before}{}{after}",
                style.detail(&format!("{number} │ ")),
                style.fault(&fault.replace('\t', " "))
            ),
            format!(
                "{}{}{}",
                style.detail(&format!("{gutter} │ ")),
                " ".repeat(before.chars().count()),
                style.fault(&marks)
            ),
            self.hint(hint),
            String::new(),
        ]
        .join("\n")
    }

    fn hint(&self, text: &str) -> String {
        self.style.detail(&format!("→ {text}"))
    }

    /// The path as the user writes it, with `~` for the home folder.
    fn shown(&self, file: &Path) -> String {
        file.strip_prefix(&self.home).map_or_else(
            |_| file.display().to_string(),
            |inner| format!("~/{}", inner.display()),
        )
    }
}

#[cfg(test)]
#[path = "settings_error_to_text_mapper_test.rs"]
mod settings_error_to_text_mapper_test;
