use std::path::Path;

use super::SettingsTextToDomainMapper;
use crate::core::application::settings_error::SettingsError;
use crate::core::domain::setting_name_enum::SettingNameEnum;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

fn read(text: &str) -> Result<TrainerSettingsValueObject, SettingsError> {
    SettingsTextToDomainMapper::new(Path::new("/h/s.yaml"), Path::new("/h"), text).settings()
}

fn wrong_setting(text: &str) -> Option<SettingNameEnum> {
    match read(text) {
        Err(SettingsError::Wrong { setting, .. }) => Some(setting),
        Ok(_) | Err(_) => None,
    }
}

#[test]
fn takes_the_defaults_for_what_is_left_out() {
    let defaults = TrainerSettingsValueObject::defaults(Path::new("/h"));
    for text in ["", "# nothing\n", "port:\n", "{}"] {
        assert_eq!(read(text), Ok(defaults.clone()), "{text}");
    }
}

#[test]
fn reads_paths_from_the_home_folder_and_from_the_root() {
    let settings = read("journal_folder: ~/j\nwords_file: /w.txt\n").unwrap();

    assert_eq!(settings.journal_folder(), Path::new("/h/j"));
    assert_eq!(settings.words_file(), Some(Path::new("/w.txt")));
}

#[test]
fn refuses_a_value_the_setting_cannot_hold() {
    let cases = [
        ("port: 80", SettingNameEnum::Port),
        ("port: 70000", SettingNameEnum::Port),
        ("port: -1", SettingNameEnum::Port),
        ("port: [4747]", SettingNameEnum::Port),
        ("network: maybe", SettingNameEnum::Network),
        ("journal_folder: here/j", SettingNameEnum::JournalFolder),
        ("journal_folder: ''", SettingNameEnum::JournalFolder),
        ("words_file: 7", SettingNameEnum::WordsFile),
    ];
    for (text, setting) in cases {
        assert_eq!(wrong_setting(text), Some(setting), "{text}");
    }
}

#[test]
fn names_an_unknown_setting_and_its_line() {
    for (text, expected) in [("port: 4747\ncolour: red", "colour"), ("\n7: red", "7")] {
        let Err(SettingsError::Unknown { place, name, .. }) = read(text) else {
            panic!("{text} was not refused as unknown");
        };
        assert_eq!((place.line, name.as_str()), (2, expected));
    }
}

#[test]
fn names_the_line_of_a_broken_text() {
    for (text, line) in [
        ("port: 4747\nnetwork: \"tr\n", 2),
        ("port: 4747\n\tnetwork: true\n", 2),
        ("# mine\njust words\n", 2),
    ] {
        let Err(SettingsError::Broken { place, reason, .. }) = read(text) else {
            panic!("{text} was not refused as broken");
        };
        assert_eq!(place.line, line, "{text}");
        assert!(!reason.contains("at line"), "{reason}");
    }
}
