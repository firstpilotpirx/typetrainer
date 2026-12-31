//! How a line is judged and which step follows.

use cucumber::{given, then, when};

use super::ladder_typing::{Typed, begin_with, get_line, line_text, reach, type_letters};
use crate::TypingWorld;
use crate::steps::typed_text::GAP_MS;

#[given(expr = "the line of the step {string} of \"b\" was typed with {int} % right")]
async fn typed_line(world: &mut TypingWorld, at: String, percent: u32) {
    begin_with(world, &["b"]).await;
    reach(world, "b", &at).await;
    type_letters(world, Typed::of_percent(percent));
}

#[given("the user typed two wrong letters, far apart, in a line of 40 and corrected both")]
async fn corrected_both(world: &mut TypingWorld) {
    begin_with(world, &["b"]).await;
    let text = line_text(world);
    assert_eq!(text.len(), 40);
    let halves = [&text[1..20], &text[21..]];
    let [first, second] = [&text[..1], &text[20..21]];
    let typed = format!("#⌫{first}{}#⌫{second}{}", halves[0], halves[1]);
    world.typist.write(&typed, GAP_MS);
}

#[given("five letters in a row were wrong in a line of 40 and the user went back")]
async fn skipped(world: &mut TypingWorld) {
    begin_with(world, &["b"]).await;
    let text = line_text(world);
    let (before, after) = text.split_at(20);
    let typed = format!("{before}{}{}{after}", "#".repeat(5), "⌫".repeat(5));
    world.typist.write(&typed, GAP_MS);
}

#[when("the next line of that mistake is made")]
#[when("the line ends")]
async fn next_line(world: &mut TypingWorld) {
    get_line(world).await;
}

#[then(expr = "it is another line, of the step {string}")]
fn of_the_step(world: &mut TypingWorld, next: String) {
    let ladder = &world.practice.ladder;
    let last = ladder.lines.last().unwrap();
    let (name, step) = ladder.last_line();
    assert_eq!([name.to_owned(), step.to_owned()], ["b".to_owned(), next]);
    assert!(
        ladder.lines[..ladder.lines.len() - 1]
            .iter()
            .all(|line| line != last)
    );
}

#[then("the step stays, because the corrected letters were not right at the first try")]
fn stays(world: &mut TypingWorld) {
    assert_eq!(world.practice.ladder.last_line(), ("b", "keys"));
    assert_eq!(world.practice.ladder.shares, [95_000]);
}

#[then("it is of the next step, because the row counts as one mistake")]
fn one_mistake(world: &mut TypingWorld) {
    assert_eq!(world.practice.ladder.last_line(), ("b", "combinations"));
    assert_eq!(world.practice.ladder.shares, [97_222]);
}
