use std::path::PathBuf;
use std::sync::atomic::Ordering;

use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::typing_test::{begin_test, call};
use super::word_list::{made_up, start_in_memory, start_trainer};
use crate::{TypingWorld, journal_folder};

const PAGE_SETTINGS: &str = "/api/page-settings";
const SETTINGS_TEXT: &str = "# My own words\nport: 4801\n";

/// Where the choices made on the page are.
fn choices_file(world: &mut TypingWorld) -> PathBuf {
    journal_folder(world).join("page-settings.yaml")
}

/// Where the settings of the user are.
fn settings_file(world: &mut TypingWorld) -> PathBuf {
    journal_folder(world).with_file_name("settings.yaml")
}

async fn open_in_memory(world: &mut TypingWorld) {
    world.list = made_up(1);
    start_in_memory(world).await;
}

/// Asks what was chosen and keeps the answer.
async fn open_page(world: &mut TypingWorld) {
    let (status, answer) = call(world, Method::GET, PAGE_SETTINGS, &Value::Null).await;
    world.results = json!([status.as_u16(), answer]);
}

#[given("no choice was ever made on the page")]
async fn never_chosen(world: &mut TypingWorld) {
    open_in_memory(world).await;
}

#[given("the trainer never ran on this computer")]
fn never_ran(world: &mut TypingWorld) {
    world.started = None;
}

#[given("the file of page choices cannot be written")]
async fn closed_file(world: &mut TypingWorld) {
    let page_settings = &world.storage.page_settings;
    page_settings.closed.store(true, Ordering::Relaxed);
    open_in_memory(world).await;
}

#[given("the file of page choices is no valid text of its format")]
fn damaged_file(world: &mut TypingWorld) {
    let file = choices_file(world);
    std::fs::create_dir(file.parent().unwrap()).unwrap();
    std::fs::write(file, "enter_at_line_end: [true").unwrap();
}

#[given("the user has a settings file")]
fn own_settings(world: &mut TypingWorld) {
    std::fs::write(settings_file(world), SETTINGS_TEXT).unwrap();
}

#[when("the user opens the page")]
async fn opens(world: &mut TypingWorld) {
    if world.started.is_none() {
        start_trainer(world).await;
    }
    open_page(world).await;
}

#[given("the user turned Enter at the end of a line on")]
#[when("the user turns Enter at the end of a line on")]
async fn turns_on(world: &mut TypingWorld) {
    if world.started.is_none() {
        start_trainer(world).await;
    }
    let choice = json!({ "enter_at_line_end": true });
    let (status, answer) = call(world, Method::PUT, PAGE_SETTINGS, &choice).await;
    world.results = json!([status.as_u16(), answer]);
}

#[when("the trainer is started again and the page is opened")]
async fn opened_again(world: &mut TypingWorld) {
    start_trainer(world).await;
    open_page(world).await;
}

fn assert_enter(world: &TypingWorld, on: bool) {
    let choice = json!({ "enter_at_line_end": on });
    assert_eq!(world.results, json!([StatusCode::OK.as_u16(), choice]));
}

#[then("Enter at the end of a line is off")]
fn enter_is_off(world: &mut TypingWorld) {
    assert_enter(world, false);
}

#[then("Enter at the end of a line is still on")]
fn enter_is_still_on(world: &mut TypingWorld) {
    assert_enter(world, true);
}

#[then("no file of page choices appears")]
fn no_choices_file(world: &mut TypingWorld) {
    assert_eq!(*world.storage.page_settings.kept.lock().unwrap(), None);
    assert!(!choices_file(world).exists());
}

#[then("the choice stands in the file beside the journal")]
fn choice_in_the_file(world: &mut TypingWorld) {
    let kept = json!([StatusCode::NO_CONTENT.as_u16(), null]);
    assert_eq!(world.results, kept);
    let text = std::fs::read_to_string(choices_file(world)).unwrap();
    assert_eq!(text, "enter_at_line_end: true\n");
}

#[then("the settings file is unchanged")]
fn settings_unchanged(world: &mut TypingWorld) {
    let text = std::fs::read_to_string(settings_file(world)).unwrap();
    assert_eq!(text, SETTINGS_TEXT);
}

#[then("tests work")]
async fn tests_work(world: &mut TypingWorld) {
    begin_test(world).await;
    assert_ne!(world.test, Vec::<String>::new());
}

#[then("the page learns that the choice is not kept for the next start")]
fn choice_is_not_kept(world: &mut TypingWorld) {
    let status = StatusCode::INTERNAL_SERVER_ERROR.as_u16();
    assert_eq!(world.results[0], json!(status));
    let message = world.results[1]["message"].as_str().unwrap();
    assert!(message.contains("cannot be kept"), "{message}");
}
