use std::path::{Path, PathBuf};

use owo_colors::OwoColorize as _;

use super::LauncherConfig;

fn printed(config: &LauncherConfig) -> String {
    let mut printed = Vec::new();
    let missing = Path::new("/h/s.yaml");
    let answer = config
        .load_settings_command()
        .run(Some(missing), &mut printed);
    assert_eq!(answer.err(), Some(1));
    String::from_utf8(printed).unwrap()
}

#[test]
fn tells_why_a_command_failed() {
    let mut printed = Vec::new();

    let code = LauncherConfig::new(PathBuf::from("/h")).failed("no words", &mut printed);

    assert_eq!((code, printed), (1, "✗ no words\n".into()));
}

#[test]
fn hands_its_home_folder_and_style_to_the_command() {
    let plain = LauncherConfig::new(PathBuf::from("/h"));
    assert!(printed(&plain).starts_with("✗ the settings file ~/s.yaml"));

    let colored = plain.styled(false, true, |_| None);
    assert!(printed(&colored).starts_with(&"✗".red().bold().to_string()));
}
