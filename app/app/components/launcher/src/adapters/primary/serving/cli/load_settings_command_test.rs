use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::LoadSettingsCommand;
use crate::adapters::primary::serving::cli::settings_error_to_text_mapper::SettingsErrorToTextMapper;
use crate::adapters::primary::serving::cli::terminal_style_config::TerminalStyleConfig;
use crate::core::application::load_settings_use_case::LoadSettingsUseCase;
use crate::core::application::settings_repository::MockSettingsRepository;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

fn command() -> LoadSettingsCommand {
    let mut repository = MockSettingsRepository::new();
    repository.expect_find().returning(|_| Ok(None));
    let home = PathBuf::from("/h");
    LoadSettingsCommand::new(
        LoadSettingsUseCase::new(
            Arc::new(repository),
            home.join("s.yaml"),
            TrainerSettingsValueObject::defaults(&home),
        ),
        SettingsErrorToTextMapper::new(home, TerminalStyleConfig::new(false)),
    )
}

#[test]
fn hands_over_the_settings_in_silence() {
    let mut printed = Vec::new();

    let answer = command().run(None, &mut printed);

    assert_eq!(answer.map(|settings| settings.port()), Ok(4747));
    assert_eq!(printed, b"");
}

#[test]
fn prints_the_reason_and_answers_with_the_exit_code() {
    let mut printed = Vec::new();

    let answer = command().run(Some(Path::new("/h/x.yaml")), &mut printed);

    assert_eq!(answer.err(), Some(1));
    assert!(String::from_utf8(printed).unwrap().contains("~/x.yaml"));
}
