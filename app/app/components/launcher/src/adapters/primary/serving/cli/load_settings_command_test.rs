use std::path::Path;

use super::LoadSettingsCommand;
use crate::core::application::settings_repository::MockSettingsRepository;
use crate::lib_test::settings_from;

fn command() -> LoadSettingsCommand {
    let mut repository = MockSettingsRepository::new();
    repository.expect_find().returning(|_| Ok(None));
    settings_from(repository)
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
