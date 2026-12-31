//! Whose line is next.

use cucumber::{given, then, when};

use super::ladder_typing::{
    Typed, begin_ladder, begin_with, named_spots, reach, turns, type_letters, type_line,
};
use crate::TypingWorld;
use crate::steps::typed_text::open_trainer;

/// Enough lines to see whose turn it is.
const NEXT_LINES: usize = 4;

#[given("the trained mistakes are \"b\", \"r\", \"ob\" and \"probably\"")]
async fn four_mistakes(world: &mut TypingWorld) {
    open_trainer(world).await;
    world.practice.ladder.wish = named_spots(&["b", "r", "ob", "probably"]);
}

#[when("practice starts and its first line ends")]
async fn starts_and_types(world: &mut TypingWorld) {
    let wish = world.practice.ladder.wish.clone();
    begin_ladder(world, wish).await;
    type_line(world, Typed::Well).await;
}

#[then("the first four lines are of \"b\", \"ob\", \"probably\" and \"r\"")]
fn in_turn(world: &mut TypingWorld) {
    let order = ["b", "ob", "probably", "r"];
    assert_eq!(world.practice.ladder.names(), order);
    assert_eq!(turns(world, 0), order);
}

#[given("\"b\" and \"ob\" are trained and \"b\" has passed all steps")]
async fn b_has_passed(world: &mut TypingWorld) {
    begin_with(world, &["b", "ob"]).await;
    loop {
        let ladder = &world.practice.ladder;
        let (name, step) = ladder.line(ladder.now());
        let (is_b, last) = (name == "b", (name, step) == ("b", "mixed"));
        type_line(world, if is_b { Typed::Well } else { Typed::Badly }).await;
        if last {
            break;
        }
    }
}

#[when("the next lines are made")]
async fn next_lines(world: &mut TypingWorld) {
    for _ in 0..NEXT_LINES {
        type_line(world, Typed::Well).await;
    }
}

#[then("all of them are of \"ob\"")]
fn only_ob(world: &mut TypingWorld) {
    let made = world.practice.ladder.lines.len() - NEXT_LINES;
    assert_eq!(turns(world, made), ["ob"; NEXT_LINES]);
}

#[given("every trained mistake has passed and time is left")]
async fn all_passed(world: &mut TypingWorld) {
    begin_with(world, &["b", "ob"]).await;
    for name in ["b", "ob"] {
        reach(world, name, "mixed").await;
        type_line(world, Typed::Well).await;
    }
}

#[then("they are of the step \"mixed\", the mistakes in turn")]
fn mixed_in_turn(world: &mut TypingWorld) {
    let ladder = &world.practice.ladder;
    let made = ladder.lines.len() - NEXT_LINES;
    assert!((made..ladder.lines.len()).all(|at| ladder.line(at).1 == "mixed"));
    let turns = turns(world, made);
    assert!(
        turns == ["b", "ob", "b", "ob"] || turns == ["ob", "b", "ob", "b"],
        "{turns:?}"
    );
}

#[given("the user types the third line")]
async fn third_line(world: &mut TypingWorld) {
    begin_with(world, &["b", "r", "ob", "probably"]).await;
    for _ in 0..2 {
        type_line(world, Typed::Well).await;
    }
    type_letters(world, Typed::Well);
}

#[then("the fourth line is typed at once and a sixth one follows it")]
async fn sixth_follows(world: &mut TypingWorld) {
    let ladder = &world.practice.ladder;
    assert_eq!((ladder.now(), ladder.lines.len()), (3, 6));
    type_line(world, Typed::Well).await;
}
