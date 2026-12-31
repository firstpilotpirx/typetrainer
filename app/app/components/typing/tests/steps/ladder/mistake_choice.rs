//! Which mistakes the trainer offers.

use axum::http::StatusCode;
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::ladder_typing::{MISTAKE_PRACTICE, ladder_refusal, names};
use super::weak_typing::{OFTEN, mistype_nine};
use crate::TypingWorld;
use crate::steps::typed_text::{Part, finish_text, open_trainer, read};

const COMMON_KINDS: [&str; 3] = ["letters", "combinations", "words"];

#[given("the user has three weak letters, three weak combinations and three weak words")]
async fn three_of_each(world: &mut TypingWorld) {
    open_trainer(world).await;
    mistype_nine(world).await;
}

#[given("the user has four weak letters")]
async fn four_letters(world: &mut TypingWorld) {
    open_trainer(world).await;
    let parts = [
        ("k", "k", 10),
        ("k", "x", 10),
        ("w", "w", 12),
        ("w", "x", 8),
        ("z", "z", 14),
        ("z", "x", 6),
        ("q", "q", 16),
        ("q", "x", 4),
    ];
    finish_text(world, 1, &parts).await;
}

#[given("the worst combinations are \"robab\", \"roba\" and \"ght\"")]
async fn overlapping(world: &mut TypingWorld) {
    open_trainer(world).await;
    let parts = [
        ("robab", "xobab", 5),
        ("roba", "roba", 3),
        ("rob", "rob", OFTEN),
        ("ght", "ght", 6),
        ("ght", "ghx", 4),
        ("ht", "ht", OFTEN),
    ];
    finish_text(world, 1, &parts).await;
    let report = read(world, "/api/weak-spots").await;
    assert_eq!(names(&report["combinations"]["spots"]), ["robab", "ght"]);
}

#[given("the user has typed nothing yet")]
async fn nothing_yet(world: &mut TypingWorld) {
    open_trainer(world).await;
}

#[given("the user typed every letter often and nearly always right")]
async fn nearly_right(world: &mut TypingWorld) {
    open_trainer(world).await;
    let letters: Vec<String> = ('a'..='z').map(String::from).collect();
    let mut parts: Vec<Part<'_>> = letters
        .iter()
        .map(|one| (one.as_str(), one.as_str(), 50))
        .collect();
    parts.push(("e", "x", 1));
    finish_text(world, 1, &parts).await;
}

#[when("the user opens My mistakes")]
async fn opens(world: &mut TypingWorld) {
    open_with(world, "all").await;
}

#[when("the user names letters")]
async fn names_letters(world: &mut TypingWorld) {
    open_with(world, "letters").await;
}

async fn open_with(world: &mut TypingWorld, of: &str) {
    world.practice.ladder.offer = read(world, MISTAKE_PRACTICE).await;
    world.practice.ladder.wish = json!({ "of": of });
}

/// The mistakes offered for the kind the user named.
fn offered(world: &TypingWorld) -> &Value {
    let ladder = &world.practice.ladder;
    &ladder.offer[ladder.wish["of"].as_str().unwrap()]
}

fn mistake(what: &str, name: &str, right: u32) -> Value {
    json!({ "what": what, "name": name, "right": right })
}

#[then("the 2 worst of each are shown with their shares, the worse one first")]
fn two_of_each(world: &mut TypingWorld) {
    let shown = [
        ("k", "w", 60_000),
        ("ob", "gh", 60_000),
        ("river", "table", 50_000),
    ];
    let worst = [50_000, 50_000, 25_000];
    let both = COMMON_KINDS.into_iter().zip(shown).zip(worst);
    let mistakes: Vec<Value> = both
        .flat_map(|((kind, (one, other, right)), worst)| {
            [mistake(kind, one, worst), mistake(kind, other, right)]
        })
        .collect();
    assert_eq!(
        offered(world),
        &json!({ "state": "found", "mistakes": mistakes })
    );
}

#[then("the 3 worst letters are shown")]
fn three_letters(world: &mut TypingWorld) {
    assert_eq!(names(&offered(world)["mistakes"]), ["k", "w", "z"]);
}

#[then("\"robab\" and \"ght\" are shown")]
fn not_overlapping(world: &mut TypingWorld) {
    let mut shown = names(&offered(world)["mistakes"]);
    shown.retain(|name| name.len() > 1);
    assert_eq!(shown, ["robab", "ght"]);
}

#[then("the trainer says that there are too few samples of every mistake")]
fn too_few(world: &mut TypingWorld) {
    assert_eq!(
        offered(world),
        &json!({ "state": "too_few", "mistakes": [] })
    );
}

#[then("the trainer says that there is no weak spot now")]
fn no_weak_spot(world: &mut TypingWorld) {
    assert_eq!(offered(world), &json!({ "state": "none", "mistakes": [] }));
}

#[then("practice cannot be started")]
async fn cannot_start(world: &mut TypingWorld) {
    let (status, answer) = ladder_refusal(world).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("no weak spot"));
}
