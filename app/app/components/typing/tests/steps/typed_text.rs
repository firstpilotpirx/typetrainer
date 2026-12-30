//! Made-up texts, what was typed for them and what the trainer says about it.

use axum::http::{Method, StatusCode};
use serde_json::Value;

use super::typing_test::{DAY, call, end_test_of};
use super::word_list::{built_in, start_in_memory};
use crate::TypingWorld;
use crate::support::typist::Typist;

/// The length of a made-up test: the longest one.
pub(super) const SECONDS: u32 = 300;
pub(super) const GAP_MS: u32 = 50;

/// A piece of a text, what was typed for it and how many times.
pub(super) type Part<'a> = (&'a str, &'a str, usize);

/// Opens a trainer without a disk; without a list of its own it has the built-in words.
pub(super) async fn open_trainer(world: &mut TypingWorld) {
    if world.started.is_some() {
        return;
    }
    if world.list.is_empty() {
        world.list = built_in();
    }
    start_in_memory(world).await;
}

/// Shows a made-up test of that number and gives what is typed in it.
pub(super) fn show_text(world: &mut TypingWorld, number: u32, parts: &[Part<'_>]) -> String {
    let row = |piece: fn(&Part<'_>) -> String| {
        let pieces: Vec<String> = parts.iter().map(piece).collect();
        pieces.concat().trim_end().to_owned()
    };
    let text = row(|&(text, _, times)| format!("{text} ").repeat(times));
    world.id = format!("ff{number:030x}");
    world.test = text.split(' ').map(str::to_owned).collect();
    world.typist = Typist::new(&world.test);
    row(|&(_, typed, times)| format!("{typed} ").repeat(times))
}

/// Types a made-up test of that number on a day, a key per `gap_ms`, and ends it.
pub(super) async fn finish_on(
    world: &mut TypingWorld,
    number: u32,
    day: &str,
    gap_ms: u32,
    parts: &[Part<'_>],
) {
    let typed = show_text(world, number, parts);
    world.typist.write(&typed, gap_ms);
    end_test_of(world, SECONDS, day).await;
}

pub(super) async fn finish_text(world: &mut TypingWorld, number: u32, parts: &[Part<'_>]) {
    finish_on(world, number, DAY, GAP_MS, parts).await;
}

pub(super) async fn read(world: &TypingWorld, path: &str) -> Value {
    let (status, answer) = call(world, Method::GET, path, &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    answer
}

pub(super) async fn report_of_all(world: &TypingWorld) -> Value {
    read(world, "/api/weak-spots").await
}

pub(super) async fn report_of_this(world: &TypingWorld) -> Value {
    read(world, &format!("/api/tests/{}/weak-spots", world.id)).await
}

/// The names and shares of right ones of a list, the weakest first.
pub(super) fn spots(list: &Value) -> Vec<(&str, u64)> {
    let spots = list["spots"].as_array().unwrap().iter();
    spots
        .map(|spot| {
            (
                spot["name"].as_str().unwrap(),
                spot["right"].as_u64().unwrap(),
            )
        })
        .collect()
}

pub(super) fn names(list: &Value) -> Vec<&str> {
    spots(list).into_iter().map(|(name, _)| name).collect()
}
