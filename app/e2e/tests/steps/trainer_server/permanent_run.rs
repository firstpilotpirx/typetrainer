//! Steps of the permanent run.

use cucumber::{given, then, when};
use tokio::net::TcpStream;

use super::assert_page;
use crate::E2eWorld;
use crate::support::network::free_port;
use crate::support::typing::type_a_test;
use crate::support::user::SETTINGS_FILE;

const JOURNAL: &str = ".local/share/typetrainer/journal.jsonl";
const SERVICE_FOLDER: &str = ".local/share/typetrainer/service";
const OFF: &str = "● the trainer does not run by itself\nTurn it on: typetrainer service on\n";

#[given(regex = "^the permanent run is off(?: and no trainer runs)?$")]
fn off(world: &mut E2eWorld) {
    world.write_settings("");
    assert!(!world.permanent_run().is_loaded());
}

#[given("the permanent run is on")]
async fn on(world: &mut E2eWorld) {
    world.write_settings("");
    turn_on(world).await;
    world.printed();
}

#[given("a test was typed")]
async fn typed(world: &mut E2eWorld) {
    (world.test, _) = type_a_test(world.address()).await;
}

#[given("the permanent run is off and a trainer started by hand runs")]
async fn started_by_hand(world: &mut E2eWorld) {
    world.start_trainer().await;
    world.assert_running();
}

#[given("the permanent run is on and the user changed the port in the settings")]
async fn changed_port(world: &mut E2eWorld) {
    on(world).await;
    world.write_settings("");
}

#[when(regex = "^the user turns the permanent run on(?: again)?$")]
async fn turn_on(world: &mut E2eWorld) {
    world.service("on").await;
}

#[when("the user turns it off")]
async fn turn_off(world: &mut E2eWorld) {
    world.service("off").await;
}

#[when("the user asks for its state")]
async fn ask_state(world: &mut E2eWorld) {
    world.service("status").await;
}

#[when("a new version is released")]
async fn release(world: &mut E2eWorld) {
    world.service("update").await;
}

#[when("the running trainer crashes")]
fn crash(world: &mut E2eWorld) {
    let run = world.permanent_run();
    run.before = run.process();
    run.crash();
}

#[when("unreleased code is started on another port")]
async fn unreleased(world: &mut E2eWorld) {
    let run = world.permanent_run();
    run.before = run.process();
    let settings = format!("port: {}\n", free_port());
    let file = world.write_file("branch.yaml", &settings);
    world
        .start_with(&["--config", file.to_str().unwrap()])
        .await;
    let start = world.last_start();
    assert_eq!(start.code, None, "{}", start.errors);
}

#[then("the command prints the version and the link, and ends")]
async fn prints_turned_on(world: &mut E2eWorld) {
    let hint = "It starts by itself after a login. Turn it off: typetrainer service off\n";
    let expected = world.always_runs().await + hint;
    assert_eq!(world.printed(), expected);
}

#[then("the command prints the version and the link")]
async fn prints_state(world: &mut E2eWorld) {
    let expected = world.always_runs().await;
    assert_eq!(world.printed(), expected);
}

#[then("the command says so and how to turn it on")]
fn says_off(world: &mut E2eWorld) {
    assert_eq!(world.printed(), OFF);
}

#[then("the trainer answers at the same link again, with no command of the user")]
async fn back_after_a_crash(world: &mut E2eWorld) {
    world.wait_for_another_process().await;
    assert_page(world.address()).await;
}

#[then("nothing answers at the link and the trainer does not come back")]
async fn gone(world: &mut E2eWorld) {
    let text = "✓ the trainer no longer runs by itself\n";
    assert_eq!(world.printed(), text);
    assert_no_trainer(world).await;
    assert!(!world.home().join(SERVICE_FOLDER).exists());
}

#[then("the journal and the settings stay as they are")]
fn files_stay(world: &mut E2eWorld) {
    let journal = std::fs::read_to_string(world.home().join(JOURNAL)).unwrap();
    assert!(journal.contains(&world.test), "{journal}");
    let settings = std::fs::read_to_string(world.home().join(SETTINGS_FILE)).unwrap();
    assert_eq!(settings, format!("port: {}\n", world.port));
}

#[then("the command fails and says to stop that trainer first")]
fn says_to_stop(world: &mut E2eWorld) {
    let address = world.address();
    let hint = "Stop it first, then run typetrainer service on again";
    let command = world.commands.last().unwrap();
    assert_eq!(command.code, Some(1), "{}", command.printed);
    assert_eq!(
        command.errors,
        format!("✗ a trainer started by hand runs: http://{address}\n{hint}\n")
    );
    assert!(!world.permanent_run().is_loaded());
}

#[then("the trainer answers at the new link")]
async fn answers_at_the_new_link(world: &mut E2eWorld) {
    prints_turned_on(world).await;
    assert_page(world.address()).await;
}

#[then("the trainer answers at the same link with the new version")]
async fn answers_with_the_new_version(world: &mut E2eWorld) {
    prints_state(world).await;
    let run = world.permanent_run();
    assert!(run.before.is_some());
    assert_ne!(run.process(), run.before);
    assert_page(world.address()).await;
}

#[then("the release succeeds")]
fn release_succeeds(world: &mut E2eWorld) {
    assert_eq!(world.printed(), OFF);
}

#[then("no trainer starts")]
async fn no_trainer(world: &mut E2eWorld) {
    assert_no_trainer(world).await;
}

/// The system starts nothing of a job that is not loaded.
async fn assert_no_trainer(world: &mut E2eWorld) {
    assert!(!world.permanent_run().is_loaded());
    assert!(TcpStream::connect(world.address()).await.is_err());
}

#[then("the running trainer keeps its version and its port")]
async fn keeps_running(world: &mut E2eWorld) {
    let run = world.permanent_run();
    assert!(run.before.is_some());
    assert_eq!(run.process(), run.before);
    ask_state(world).await;
    prints_state(world).await;
    assert_page(world.address()).await;
}
