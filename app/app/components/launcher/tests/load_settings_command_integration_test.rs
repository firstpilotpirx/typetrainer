//! What the user sees when the settings are wrong.

use launcher::LauncherConfig;

#[cfg(test)]
fn printed(text: &str, colored: bool) -> String {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("s.yaml");
    std::fs::write(&file, text).unwrap();
    let mut printed = Vec::new();
    let answer = LauncherConfig::new(home.path().to_path_buf())
        .styled(!colored, true, |_| None)
        .load_settings_command()
        .run(Some(&file), &mut printed);
    assert_eq!(answer.err(), Some(1));
    String::from_utf8(printed).unwrap()
}

#[test]
fn shows_the_line_with_the_fault_marked() {
    assert_eq!(
        printed("port: abc\n", false),
        "✗ ~/s.yaml:1\n\
         1 │ port: abc\n  \
           │       ^^^ a number from 1024 to 65535 is needed\n\
         → for example port: 4747\n"
    );
}

#[test]
fn colors_the_report_only_when_asked() {
    assert!(printed("port: abc\n", true).contains("\u{1b}["));
    assert!(!printed("port: abc\n", false).contains("\u{1b}["));
}
