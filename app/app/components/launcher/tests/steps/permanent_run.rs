//! Steps of the permanent run, a part of the `trainer-server` capability.

use cucumber::{given, then, when};
use launcher::LauncherConfig;
use tempfile::TempDir;

use crate::LauncherWorld;
use crate::fake_computer::{FakeComputer, REASON};

const OLD: &str = "1.0.0";
const NEW: &str = "2.0.0";
const PORT: u16 = 4747;
const CHANGED_PORT: u16 = 4748;
const SETTINGS_FILE: &str = ".config/typetrainer/config.yaml";

/// A home folder whose settings name the port; the program at hand is of this version.
fn with_settings(world: &mut LauncherWorld, version: &str, port: u16) {
    let home = TempDir::new().unwrap();
    let file = home.path().join(SETTINGS_FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, format!("port: {port}\n")).unwrap();
    world.home = Some(home);
    let mut state = world.computer.state();
    state.port = port;
    version.clone_into(&mut state.programs.at_hand);
}

/// The command of the permanent run with this name, and what it gave.
async fn run(world: &mut LauncherWorld, command: &str) {
    let launcher = LauncherConfig::new(world.home.as_ref().unwrap().path().to_path_buf());
    let ports = FakeComputer::ports(&world.computer);
    let version = world.computer.state().programs.at_hand.clone();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = match command {
        "on" => {
            let command = launcher.turn_on_command(&version, &ports);
            command.run(&mut out, &mut err).await
        }
        "off" => {
            let command = launcher.turn_off_command(&version, &ports);
            command.run(&mut out, &mut err).await
        }
        "update" => {
            let command = launcher.update_permanent_run_command(&version, &ports);
            command.run(&mut out, &mut err).await
        }
        _ => {
            let command = launcher.show_permanent_run_command(&version, &ports);
            command.run(&mut out, &mut err).await
        }
    };
    world.exit_code = Some(code);
    out.extend(err);
    world.printed = String::from_utf8(out).unwrap();
}

async fn release(world: &mut LauncherWorld, version: &str) {
    version.clone_into(&mut world.computer.state().programs.at_hand);
    run(world, "update").await;
}

fn assert_printed(world: &LauncherWorld, code: u8, texts: &[&str]) {
    assert_eq!(world.exit_code, Some(code), "{}", world.printed);
    for text in texts {
        assert!(world.printed.contains(text), "{text}: {}", world.printed);
    }
}

#[given("the permanent run is off and no trainer runs")]
#[given("the permanent run is off")]
fn off(world: &mut LauncherWorld) {
    with_settings(world, OLD, PORT);
}

#[given("the permanent run is on")]
#[given("the permanent run is on with an older version")]
async fn on(world: &mut LauncherWorld) {
    with_settings(world, OLD, PORT);
    run(world, "on").await;
    assert_printed(world, 0, &[OLD]);
}

#[given("the permanent run is on and a test is under way")]
async fn on_while_typing(world: &mut LauncherWorld) {
    on(world).await;
    world.computer.type_for(45);
}

#[given("the permanent run is off and a trainer started by hand runs")]
fn by_hand(world: &mut LauncherWorld) {
    with_settings(world, OLD, PORT);
    world.computer.state().by_hand = Some(PORT);
}

#[given("another program uses the trainer's port")]
fn other_program(world: &mut LauncherWorld) {
    with_settings(world, OLD, PORT);
    world.computer.state().other_program = Some(PORT);
}

#[given("the permanent run is on and the user changed the port in the settings")]
async fn changed_port(world: &mut LauncherWorld) {
    on(world).await;
    with_settings(world, OLD, CHANGED_PORT);
}

#[given("a computer without macOS")]
fn other_system(world: &mut LauncherWorld) {
    with_settings(world, OLD, PORT);
    world.computer.state().other_system = true;
}

#[given("the last update failed and the previous version runs")]
async fn failed_update(world: &mut LauncherWorld) {
    on(world).await;
    world.computer.state().programs.broken = Some(NEW.to_owned());
    release(world, NEW).await;
    assert_printed(world, 1, &[NEW]);
}

#[given("an update failed and a later one worked")]
async fn later_update(world: &mut LauncherWorld) {
    failed_update(world).await;
    release(world, "2.0.1").await;
    assert_printed(world, 0, &["2.0.1"]);
}

#[given("the permanent run is on and the trainer does not answer")]
async fn silent(world: &mut LauncherWorld) {
    on(world).await;
    let mut state = world.computer.state();
    state.running = None;
    state.log.push(format!("✗ {REASON}"));
}

#[when("the user turns the permanent run on")]
#[when("the user turns the permanent run on again")]
async fn turn_on(world: &mut LauncherWorld) {
    run(world, "on").await;
}

#[when("the user turns it off")]
async fn turn_off(world: &mut LauncherWorld) {
    run(world, "off").await;
}

#[when("a new version is released")]
async fn released(world: &mut LauncherWorld) {
    release(world, NEW).await;
}

#[when("a version is released that does not start")]
async fn broken_released(world: &mut LauncherWorld) {
    world.computer.state().programs.broken = Some(NEW.to_owned());
    release(world, NEW).await;
}

#[when("the user asks for its state")]
#[when("the user asks for the state")]
async fn ask(world: &mut LauncherWorld) {
    run(world, "status").await;
}

#[then("the command prints the version and the link, and ends")]
#[then("the command prints the version and the link")]
fn prints_link(world: &mut LauncherWorld) {
    let first = format!("✓ typetrainer {OLD} always runs: http://127.0.0.1:{PORT}\n");
    assert_printed(world, 0, &[&first]);
}

fn assert_runs(world: &LauncherWorld, version: &str, port: u16) {
    let running = world.computer.state().running.clone();
    assert_eq!(
        running,
        Some((version.to_owned(), port)),
        "{}",
        world.printed
    );
}

#[then("the page opens at that link")]
#[then("the previous version answers at the same link")]
fn old_runs(world: &mut LauncherWorld) {
    assert_runs(world, OLD, PORT);
}

#[then("the trainer answers at the same link with the new version")]
fn new_runs(world: &mut LauncherWorld) {
    assert_runs(world, NEW, PORT);
}

#[then("the trainer answers at the new link")]
fn runs_at_new_port(world: &mut LauncherWorld) {
    assert_printed(world, 0, &["http://127.0.0.1:4748\n"]);
    assert_runs(world, OLD, CHANGED_PORT);
}

#[then("the older version runs until the typing is over, and then the new one")]
fn waited(world: &mut LauncherWorld) {
    assert_printed(world, 0, &["● a test is under way", NEW]);
    assert!(!world.computer.state().interrupted);
    assert_runs(world, NEW, PORT);
}

#[then("nothing answers at the link and the trainer does not come back")]
fn stays_off(world: &mut LauncherWorld) {
    assert_printed(world, 0, &["✓ the trainer no longer runs by itself"]);
    assert_nothing_installed(world);
}

fn assert_nothing_installed(world: &LauncherWorld) {
    let state = world.computer.state();
    assert!(!state.job && state.running.is_none() && state.programs.installed.is_none());
}

#[then("the settings stay as they are")]
fn settings_stay(world: &mut LauncherWorld) {
    let home = world.home.as_ref().unwrap().path();
    let settings = std::fs::read_to_string(home.join(SETTINGS_FILE)).unwrap();
    assert_eq!(settings, format!("port: {PORT}\n"));
}

#[then("the command fails and says to stop that trainer first")]
fn says_stop_first(world: &mut LauncherWorld) {
    assert_printed(
        world,
        1,
        &["a trainer started by hand runs", "Stop it first"],
    );
    assert_nothing_installed(world);
}

#[then("the command fails, names the busy port and says how to choose another one")]
fn names_busy_port(world: &mut LauncherWorld) {
    let hint = format!("such as port: 4748, in ~/{SETTINGS_FILE}");
    assert_printed(world, 1, &["port 4747 is used by another program", &hint]);
}

#[then("the permanent run stays off")]
#[then("no trainer starts")]
fn nothing_installed(world: &mut LauncherWorld) {
    assert_nothing_installed(world);
}

#[then("the command fails and says that the permanent run needs macOS")]
fn needs_macos(world: &mut LauncherWorld) {
    assert_printed(world, 1, &["the permanent run needs macOS"]);
}

#[then("the release succeeds")]
fn release_succeeds(world: &mut LauncherWorld) {
    assert_printed(world, 0, &["● the trainer does not run by itself"]);
}

#[then("the reason is kept for the state of the permanent run")]
async fn reason_kept(world: &mut LauncherWorld) {
    assert_printed(world, 1, &["2.0.0 did not start; 1.0.0 runs again", REASON]);
    run(world, "status").await;
    assert_printed(world, 0, &["the update to 2.0.0 failed", REASON]);
}

#[then("the command says so and how to turn it on")]
fn says_off(world: &mut LauncherWorld) {
    let hint = "Turn it on: typetrainer service on";
    assert_printed(world, 0, &["● the trainer does not run by itself", hint]);
}

#[then("the command prints the running version, the version that failed, when and why")]
fn prints_failed_update(world: &mut LauncherWorld) {
    let years = ["failed on 1969-12-31 ", "failed on 1970-01-01 "];
    let texts = [
        "typetrainer 1.0.0 always runs",
        "the update to 2.0.0",
        REASON,
    ];
    assert_printed(world, 0, &texts);
    assert!(
        years.iter().any(|year| world.printed.contains(year)),
        "{}",
        world.printed
    );
}

#[then("the command prints no failed update")]
fn no_failed_update(world: &mut LauncherWorld) {
    assert_printed(world, 0, &["typetrainer 2.0.1 always runs"]);
    assert!(!world.printed.contains("failed"), "{}", world.printed);
}

#[then(
    "the command says that it does not answer, prints the last lines the trainer wrote and ends with an error"
)]
fn says_silent(world: &mut LauncherWorld) {
    assert_printed(world, 1, &["does not answer", REASON]);
}
