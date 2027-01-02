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

/// Puts a file of page choices in place before the trainer starts.
fn write_choices(world: &mut TypingWorld, text: &str) {
    let file = choices_file(world);
    std::fs::create_dir(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

async fn open_in_memory(world: &mut TypingWorld) {
    world.list = made_up(1);
    start_in_memory(world).await;
}

/// Keeps a choice in the running trainer and keeps its answer.
async fn choose(world: &mut TypingWorld, choice: &Value) {
    let (status, answer) = call(world, Method::PUT, PAGE_SETTINGS, choice).await;
    world.results = json!([status.as_u16(), answer]);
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
    write_choices(world, "enter_at_line_end: [true");
}

#[given("the file of page choices was written before keyboards could be chosen")]
fn older_file(world: &mut TypingWorld) {
    write_choices(world, "enter_at_line_end: true\n");
}

#[given("the file of page choices names a keyboard the trainer does not know")]
fn unknown_keyboard(world: &mut TypingWorld) {
    let text = "enter_at_line_end: true\nkeyboard: ball\nlayout: colemak\n";
    write_choices(world, text);
}

#[given("the file of page choices was written before the keyboard could be shown below the text")]
fn file_without_the_shown_keyboard(world: &mut TypingWorld) {
    let text = "enter_at_line_end: true\nkeyboard: dactyl_3x5\nlayout: colemak\n";
    write_choices(world, text);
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
    choose(world, &json!({ "enter_at_line_end": true })).await;
}

#[given("Enter at the end of a line is kept on")]
async fn on_in_memory(world: &mut TypingWorld) {
    open_in_memory(world).await;
    choose(world, &json!({ "enter_at_line_end": true })).await;
}

#[given("the user picked Dactyl 3×5 and Colemak")]
async fn picked_both(world: &mut TypingWorld) {
    start_trainer(world).await;
    choose(
        world,
        &json!({ "keyboard": "dactyl_3x5", "layout": "colemak" }),
    )
    .await;
}

#[given("the user picked the Totem")]
async fn picked_totem(world: &mut TypingWorld) {
    start_trainer(world).await;
    choose(world, &json!({ "keyboard": "totem" })).await;
}

#[given("the user turned the keyboard on in a lesson")]
#[when("the user turns the keyboard on in a lesson")]
async fn shows_in_lessons(world: &mut TypingWorld) {
    choose(world, &json!({ "keyboard_in_lessons": true })).await;
    open_page(world).await;
}

#[when("the user picks Dactyl 3×5")]
async fn picks_dactyl(world: &mut TypingWorld) {
    choose(world, &json!({ "keyboard": "dactyl_3x5" })).await;
    open_page(world).await;
}

#[when("the user picks Dactyl 3×5 and the trainer is started again")]
async fn picks_and_starts_again(world: &mut TypingWorld) {
    choose(world, &json!({ "keyboard": "dactyl_3x5" })).await;
    opened_again(world).await;
}

#[when("the trainer is started again and the page is opened")]
async fn opened_again(world: &mut TypingWorld) {
    start_trainer(world).await;
    open_page(world).await;
}

fn assert_enter(world: &TypingWorld, on: bool) {
    assert_eq!(world.results[0], json!(StatusCode::OK.as_u16()));
    assert_eq!(world.results[1]["enter_at_line_end"], json!(on));
}

#[then(regex = "^the keyboard is (standard|Dactyl 3×5) with (QWERTY|Colemak)$")]
fn keyboard_is(world: &mut TypingWorld, keyboard: String, layout: String) {
    let id = |name: String| name.to_lowercase().replace(' ', "_").replace('×', "x");
    let [keyboard, layout] = [keyboard, layout].map(id);
    let answer = &world.results[1];
    assert_eq!(answer["keyboard"], json!(keyboard));
    assert_eq!(answer["layout"], json!(layout));
}

#[then("the keyboard is the Totem")]
fn keyboard_is_totem(world: &mut TypingWorld) {
    assert_eq!(world.results[1]["keyboard_shape"], json!("totem"));
}

#[then(regex = "^the keyboard is (on|off) for lessons and (on|off) for tests$")]
fn keyboard_is_shown(world: &mut TypingWorld, lessons: String, tests: String) {
    let answer = &world.results[1];
    let shown = [&answer["keyboard_in_lessons"], &answer["keyboard_in_tests"]];
    let expected = [lessons, tests].map(|state| json!(state == "on"));
    assert_eq!(shown, expected.each_ref());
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
    let first = "enter_at_line_end: true\nkeyboard: standard\nlayout: qwerty\n";
    let shown = "keyboard_in_lessons: false\nkeyboard_in_tests: false\n";
    assert_eq!(text, format!("{first}{shown}"));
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
