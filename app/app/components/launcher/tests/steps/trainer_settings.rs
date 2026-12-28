//! Steps of the `trainer-settings` capability.

use cucumber::{given, then, when};
use launcher::LauncherConfig;

use crate::LauncherWorld;

const FILE: &str = ".config/typetrainer/config.yaml";

fn write_settings(world: &mut LauncherWorld, text: &str, fault_line: usize) {
    let home = tempfile::tempdir().expect("a temporary home folder");
    let file = home.path().join(FILE);
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("the settings folder");
    std::fs::write(&file, text).expect("the settings file");
    world.home = Some(home);
    world.fault_line = fault_line;
}

#[given("the settings file holds a port that is not a valid port")]
fn wrong_port(world: &mut LauncherWorld) {
    write_settings(world, "network: false\nport: abc\n", 2);
}

#[given("the settings file holds a setting the trainer does not know")]
fn unknown_setting(world: &mut LauncherWorld) {
    write_settings(world, "port: 4748\n\ncolour: red\n", 3);
}

#[given("the settings file is not valid text of its format")]
fn broken_text(world: &mut LauncherWorld) {
    write_settings(world, "port: 4748\nnetwork: \"tr\n", 2);
}

#[when("the user starts the trainer")]
fn start(world: &mut LauncherWorld) {
    let home = world.home.as_ref().expect("a home folder").path();
    let mut printed = Vec::new();
    let answer = LauncherConfig::new(home.to_path_buf())
        .load_settings_command()
        .run(None, &mut printed);
    world.exit_code = answer.err();
    world.printed = String::from_utf8(printed).expect("printed text");
}

#[then("the start fails and names the file and the line")]
fn fails_with_place(world: &mut LauncherWorld) {
    assert_eq!(world.exit_code, Some(1), "{}", world.printed);
    let place = format!("~/{FILE}:{}", world.fault_line);
    assert!(world.printed.contains(&place), "{}", world.printed);
}

#[then("it names the setting and the allowed values")]
fn names_setting(world: &mut LauncherWorld) {
    assert!(world.printed.contains("port"), "{}", world.printed);
    assert!(
        world.printed.contains("from 1024 to 65535"),
        "{}",
        world.printed
    );
}

#[then("it names the unknown setting and the known ones")]
fn names_unknown_and_known(world: &mut LauncherWorld) {
    for name in ["colour", "port", "network", "journal_folder", "words_file"] {
        assert!(world.printed.contains(name), "{name}: {}", world.printed);
    }
}
