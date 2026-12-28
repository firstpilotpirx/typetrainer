use std::path::PathBuf;

use super::SettingsError;
use crate::core::domain::setting_name_enum::SettingNameEnum;
use crate::core::domain::source_place_value_object::SourcePlaceValueObject;

const LINE: usize = 3;

fn place() -> SourcePlaceValueObject {
    SourcePlaceValueObject {
        line: LINE,
        column: 1,
        length: 1,
        code: "port: abc".to_owned(),
    }
}

#[test]
fn names_the_file_in_every_case() {
    let file = PathBuf::from("/h/s.yaml");
    let reason = "no rights".to_owned();
    let errors = [
        SettingsError::Missing { file: file.clone() },
        SettingsError::Unreadable {
            file: file.clone(),
            reason: reason.clone(),
        },
        SettingsError::Broken {
            file: file.clone(),
            place: place(),
            reason,
        },
        SettingsError::Unknown {
            file,
            place: place(),
            name: "colour".to_owned(),
        },
    ];

    for error in errors {
        assert!(error.to_string().contains("/h/s.yaml"), "{error}");
    }
}

#[test]
fn names_the_line_the_setting_and_its_values() {
    let error = SettingsError::Wrong {
        file: PathBuf::from("/h/s.yaml"),
        place: place(),
        setting: SettingNameEnum::Port,
    };

    assert_eq!(
        error.to_string(),
        "/h/s.yaml:3: port: a number from 1024 to 65535 is needed"
    );
}
