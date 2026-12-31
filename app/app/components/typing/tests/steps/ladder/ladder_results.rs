//! What the results say and what is practised again.

use cucumber::{given, then, when};
use serde_json::json;

use super::ladder_typing::{Typed, begin_ladder, begin_with, end_ladder, names, type_line};
use crate::TypingWorld;
use crate::steps::practice_by_mistakes::begin_with_r_and_b;
use crate::steps::typed_text::{GAP_MS, finish_on, read, spots};
use crate::steps::weak_spots::LAST_DAYS;

#[given(
    "\"b\" passed all steps and \"ght\" got a first line of 85 % and a last one of 93 % in the step \"words\""
)]
async fn passed_and_stopped(world: &mut TypingWorld) {
    begin_with(world, &["b", "ght"]).await;
    let mut passed = false;
    loop {
        let ladder = &world.practice.ladder;
        let at = ladder.now();
        let (name, step) = ladder.line(at);
        let how = match (name, step) {
            _ if at < 2 => Typed::Badly,
            ("ght", "words") => Typed::Fairly,
            _ => Typed::Well,
        };
        let ends = passed && name == "ght";
        passed |= (name, step) == ("b", "mixed");
        type_line(world, how).await;
        if ends {
            break;
        }
    }
}

#[when("the time is over")]
#[when("the results are shown")]
async fn time_is_over(world: &mut TypingWorld) {
    end_ladder(world).await;
}

#[then(
    "the results show \"b\" as passed and \"ght\" as stopped at \"words\", each from its first to its last share"
)]
fn both_told(world: &mut TypingWorld) {
    let ladder = &world.practice.ladder;
    let of = |name: &str, step: &str| {
        let of_step = (0..ladder.now()).filter(|&at| ladder.line(at) == (name, step));
        of_step.map(|at| ladder.shares[at]).collect::<Vec<u64>>()
    };
    let passed_with = of("b", "mixed")[0];
    let trained = json!([
        { "what": "letters", "name": "b", "first_right": ladder.shares[0],
            "last_right": passed_with, "step": "mixed", "passed": true },
        { "what": "combinations", "name": "ght", "first_right": ladder.shares[1],
            "last_right": of("ght", "words").last(), "step": "words", "passed": false },
    ]);
    assert_eq!(world.results["trained"], trained);
}

#[given("the user stopped before the first line of \"through\" was finished")]
async fn before_through(world: &mut TypingWorld) {
    begin_with(world, &["b", "through"]).await;
    type_line(world, Typed::Well).await;
    world.typist.letter(SECOND_LINE_MS, true);
}

/// A time after the first line.
const SECOND_LINE_MS: u32 = 10_000;

#[then("\"through\" is not among the trained mistakes")]
fn no_through(world: &mut TypingWorld) {
    assert_eq!(names(&world.results["trained"]), ["b"]);
}

#[given("the results of My mistakes are shown and \"b\" is no longer among the worst")]
async fn b_is_learned(world: &mut TypingWorld) {
    begin_with_r_and_b(world).await;
    type_line(world, Typed::Well).await;
    end_ladder(world).await;
    assert_eq!(names(&world.results["trained"]), ["r"]);
    for (day, number) in LAST_DAYS.into_iter().zip(2..) {
        finish_on(world, number, day, GAP_MS, &[("b", "b", 50)]).await;
    }
}

#[when("the user practises again")]
async fn again(world: &mut TypingWorld) {
    let wish = world.practice.ladder.wish.clone();
    begin_ladder(world, wish).await;
}

#[then("the mistakes are picked anew and \"b\" is not among them")]
async fn without_b(world: &mut TypingWorld) {
    let report = read(world, "/api/weak-spots").await;
    let mut weak = spots(&report["letters"]).into_iter();
    assert!(weak.all(|(name, _)| name != "b"));
    assert_eq!(world.practice.ladder.names(), ["r"]);
}
