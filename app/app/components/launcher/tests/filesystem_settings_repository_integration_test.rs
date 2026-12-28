//! The settings on a real disk, read through the component.

use std::path::{Path, PathBuf};

use launcher::LauncherConfig;
use tempfile::TempDir;

const FILE: &str = ".config/typetrainer/config.yaml";

#[cfg(test)]
fn home_with(text: &str) -> TempDir {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join(FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
    home
}

#[cfg(test)]
fn refused(home: &Path, file: Option<&Path>) -> String {
    let mut printed = Vec::new();
    let answer = LauncherConfig::new(home.to_path_buf())
        .load_settings_command()
        .run(file, &mut printed);
    assert_eq!(answer.err(), Some(1));
    String::from_utf8(printed).unwrap()
}

/// The port, whether the network may open the page, the journal folder and the word list.
#[cfg(test)]
fn read(home: &Path, file: Option<&Path>) -> (u16, bool, PathBuf, Option<PathBuf>) {
    let settings = LauncherConfig::new(home.to_path_buf())
        .load_settings_command()
        .run(file, &mut Vec::new())
        .unwrap();
    (
        settings.port(),
        settings.network(),
        settings.journal_folder().to_owned(),
        settings.words_file().map(Path::to_owned),
    )
}

#[test]
fn reads_every_setting() {
    let home = home_with(
        "port: 5000\nnetwork: true\njournal_folder: ~/journal\nwords_file: /lists/own.txt\n",
    );

    let (port, network, journal_folder, words_file) = read(home.path(), None);

    assert_eq!(port, 5000);
    assert!(network);
    assert_eq!(journal_folder, home.path().join("journal"));
    assert_eq!(words_file, Some("/lists/own.txt".into()));
}

#[test]
fn takes_the_defaults_without_a_file_and_creates_none() {
    let home = tempfile::tempdir().unwrap();

    let (port, ..) = read(home.path(), None);

    assert_eq!(port, 4747);
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
}

#[test]
fn reads_only_the_named_file() {
    let home = home_with("port: 5000\nnetwork: true\n");
    let other = home.path().join("other.yaml");
    std::fs::write(&other, "port: 6000\n").unwrap();

    let (port, network, ..) = read(home.path(), Some(&other));

    assert_eq!((port, network), (6000, false));
}

#[test]
fn refuses_a_named_file_that_is_missing() {
    let home = tempfile::tempdir().unwrap();

    let printed = refused(home.path(), Some(&home.path().join("other.yaml")));

    assert!(printed.contains("~/other.yaml"), "{printed}");
}

#[test]
fn refuses_a_folder_in_place_of_the_file() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(FILE)).unwrap();

    let printed = refused(home.path(), None);

    assert!(printed.contains(&format!("~/{FILE}")), "{printed}");
}
