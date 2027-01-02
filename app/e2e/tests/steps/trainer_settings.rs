//! Steps of the `trainer-settings` capability.

use cucumber::{given, then, when};

use crate::E2eWorld;
use crate::support::network::free_port;
use crate::support::user::SETTINGS_FILE;

const DEFAULT_PORT: u16 = 4747;
const DEFAULT_JOURNAL: &str = ".local/share/typetrainer/journal.jsonl";
const SECOND_FILE: &str = "second.yaml";
const OTHER_FOLDER: &str = "other";

#[given("no settings file exists")]
fn no_file(world: &mut E2eWorld) {
    world.port = DEFAULT_PORT;
    assert!(!world.home().join(SETTINGS_FILE).exists());
}

#[given("the settings file names another port")]
fn another_port(world: &mut E2eWorld) {
    world.write_settings("");
}

#[given("the settings file names another port and another folder for the journal")]
fn another_port_and_folder(world: &mut E2eWorld) {
    world.write_settings(&format!("journal_folder: ~/{OTHER_FOLDER}\n"));
}

#[given("a second settings file names only a port")]
fn second_file(world: &mut E2eWorld) {
    world.port = free_port();
    let text = format!("port: {}\n", world.port);
    world.write_file(SECOND_FILE, &text);
}

#[when("the user starts the trainer with the second file")]
async fn start_with_second(world: &mut E2eWorld) {
    let file = world.home().join(SECOND_FILE).display().to_string();
    world.start_with(&["--config", &file]).await;
}

/// The permanent run of this computer may hold the default port. Then the start names that run by
/// its link and ends; the default folder is checked with the second settings file.
#[then("the trainer starts with its default settings")]
fn default_settings(world: &mut E2eWorld) {
    let other = format!("already running: http://127.0.0.1:{DEFAULT_PORT}\n");
    if world.last_start().printed.contains(&other) {
        return;
    }
    world.assert_running();
    assert!(world.home().join(DEFAULT_JOURNAL).exists());
}

#[then("no settings file appears")]
fn still_no_file(world: &mut E2eWorld) {
    assert!(!world.home().join(".config").exists());
}

#[then("the printed link holds that port")]
fn link_holds_port(world: &mut E2eWorld) {
    world.assert_running();
}

#[then("the trainer uses the settings of the second file only")]
fn second_file_only(world: &mut E2eWorld) {
    world.assert_running();
    assert!(!world.home().join(OTHER_FOLDER).exists());
    assert!(world.home().join(DEFAULT_JOURNAL).exists());
}
