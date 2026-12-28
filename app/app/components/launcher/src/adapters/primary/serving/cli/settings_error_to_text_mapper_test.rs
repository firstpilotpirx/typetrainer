use std::path::PathBuf;

use super::SettingsErrorToTextMapper;
use crate::adapters::primary::serving::cli::terminal_style_config::TerminalStyleConfig;
use crate::core::application::settings_error::SettingsError;
use crate::core::domain::source_place_value_object::SourcePlaceValueObject;

fn text(error: &SettingsError) -> String {
    let style = TerminalStyleConfig::new(false);
    SettingsErrorToTextMapper::new(PathBuf::from("/h"), style).text(error)
}

fn place(line: usize, column: usize, length: usize, code: &str) -> SourcePlaceValueObject {
    SourcePlaceValueObject {
        line,
        column,
        length,
        code: code.to_owned(),
    }
}

#[test]
fn keeps_the_marks_under_the_fault_for_a_long_line_number_and_a_tab() {
    let error = SettingsError::Unknown {
        file: PathBuf::from("/h/s.yaml"),
        place: place(12, 2, 6, "\tcolour: red"),
        name: "colour".to_owned(),
    };

    assert_eq!(
        text(&error),
        concat!(
            "✗ ~/s.yaml:12\n",
            "12 │  colour: red\n",
            "   │  ^^^^^^ unknown setting colour\n",
            "→ known settings: port, network, journal_folder, words_file\n",
        )
    );
}

#[test]
fn marks_the_end_of_a_line_that_stops_too_early() {
    let error = SettingsError::Broken {
        file: PathBuf::from("/x/s.yaml"),
        place: place(1, 4, 1, "a: "),
        reason: "not valid YAML".to_owned(),
    };

    let printed = text(&error);

    assert!(printed.starts_with("✗ /x/s.yaml:1\n1 │ a: \n  │    ^ not valid"));
}

#[test]
fn names_a_file_it_cannot_read_without_a_place() {
    let missing = SettingsError::Missing {
        file: PathBuf::from("/h/s.yaml"),
    };
    let unreadable = SettingsError::Unreadable {
        file: PathBuf::from("/h/s.yaml"),
        reason: "no rights".to_owned(),
    };

    assert!(text(&missing).starts_with("✗ the settings file ~/s.yaml does not exist\n→ "));
    assert!(text(&unreadable).starts_with("✗ cannot read ~/s.yaml: no rights\n→ "));
}
