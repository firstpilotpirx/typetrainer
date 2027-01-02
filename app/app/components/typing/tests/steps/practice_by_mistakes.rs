use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::ladder::ladder_typing::{Typed, begin_ladder, begin_lesson, lesson_of, type_line};
use super::practice::{WARM_UP, begin_practice, open, refusal};
use super::typed_text::{finish_text, open_trainer, report_of_all, spots};
use super::typing_test::call;
use crate::TypingWorld;
use crate::support::practice_wish::NamedChoice;

/// How many words after the warm-up of a minute hold a mistake: half of them.
const HALF: usize = 140;
/// Half of the numbers of a minute, which have no warm-up.
const HALF_OF_THE_NUMBERS: usize = 150;

/// "r" is the worst letter, then "b".
pub(super) async fn mistype_r_and_b(world: &mut TypingWorld) {
    let parts = [("r", "r", 12), ("r", "x", 8), ("b", "b", 16), ("b", "x", 4)];
    finish_text(world, 1, &parts).await;
}

/// Starts practice of the two mistyped letters.
pub(super) async fn begin_with_r_and_b(world: &mut TypingWorld) {
    open_trainer(world).await;
    mistype_r_and_b(world).await;
    begin_ladder(world, json!({ "of": "letters" })).await;
    assert_eq!(world.practice.ladder.names(), ["r", "b"]);
}

#[given("the user often mistypes \"ent\" and \"ing\" and rarely other combinations of 3 letters")]
async fn mistypes_two(world: &mut TypingWorld) {
    open_trainer(world).await;
    let parts = [
        ("sent", "sent", 5),
        ("sent", "senx", 5),
        ("king", "king", 8),
        ("king", "kinx", 2),
        ("the", "the", 30),
    ];
    finish_text(world, 1, &parts).await;
}

#[when(regex = "^the mistakes of the (.+) are asked for$")]
async fn mistakes_of(world: &mut TypingWorld, named: NamedChoice) {
    world.practice.choose(named.by_mistakes());
    open(world).await;
}

#[then("\"ent\" and \"ing\" are given with their share of right ones, the worse one first")]
fn two_shown(world: &mut TypingWorld) {
    let mistakes = world.practice.mistakes();
    assert_eq!(mistakes["state"], "found");
    assert_eq!(spots(mistakes), [("ent", 50_000), ("ing", 80_000)]);
}

#[given(
    "the user is in practice of letters by mistakes, and another letter has just become one of the 3 worst"
)]
async fn another_letter(world: &mut TypingWorld) {
    begin_with_r_and_b(world).await;
    finish_text(world, 2, &[("m", "m", 5), ("m", "x", 15)]).await;
}

#[when("the user asks for a new text after the results")]
async fn asks_again(world: &mut TypingWorld) {
    begin_ladder(world, json!({ "of": "letters" })).await;
}

#[then("the new text trains that letter too")]
fn trains_it(world: &mut TypingWorld) {
    assert_eq!(world.practice.ladder.names(), ["m", "r", "b"]);
    assert_eq!(world.practice.ladder.line(0).0, "m");
    assert!(world.test[0].contains('m'));
}

#[given("the user's worst letters are \"r\" and \"b\"")]
async fn worst_letters(world: &mut TypingWorld) {
    open_trainer(world).await;
    mistype_r_and_b(world).await;
}

#[given("the user's worst digit is \"7\"")]
async fn worst_digit(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("7", "7", 5), ("7", "x", 5)]).await;
}

/// Reads what the trainer says about the group; there is a text only with a mistake.
#[when(regex = "^a text of (.+ by mistakes) is asked for$")]
async fn text_of(world: &mut TypingWorld, named: NamedChoice) {
    world.practice.choose(named);
    open(world).await;
    if world.practice.mistakes()["state"] == "found" {
        begin_practice(world).await;
    }
}

#[then(
    "half of the later words hold \"r\" or \"b\" and the others are ordinary words without them"
)]
fn half_hold(world: &mut TypingWorld) {
    let later = &world.test[WARM_UP..];
    let holding = later.iter().filter(|word| word.contains(['r', 'b']));
    assert_eq!(holding.count(), HALF);
    assert_eq!(later.len(), 2 * HALF);
    assert!(later.iter().all(|word| world.list.contains(word)));
}

#[then("half of the numbers hold \"7\" beside other digits and the rest are numbers without it")]
fn half_of_the_numbers(world: &mut TypingWorld) {
    let digits = |number: &String| number.chars().all(|digit| digit.is_ascii_digit());
    assert!(world.test.iter().all(digits));
    let with: Vec<&String> = world.test.iter().filter(|n| n.contains('7')).collect();
    assert_eq!(with.len(), HALF_OF_THE_NUMBERS);
    assert_eq!(world.test.len(), 2 * HALF_OF_THE_NUMBERS);
    assert!(
        with.iter()
            .all(|number| number.contains(|digit| digit != '7'))
    );
}

#[given("the user has typed no symbol yet")]
async fn no_symbol(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("the", "the", 20)]).await;
}

#[given("the user typed the letters of the home row often and nearly always right")]
async fn home_row(world: &mut TypingWorld) {
    open_trainer(world).await;
    let row = ["a", "s", "d", "f", "g", "h", "j", "k", "l"];
    let mut parts = row.map(|letter| (letter, letter, 30)).to_vec();
    parts.extend([("a", "x", 1), ("r", "x", 20)]);
    finish_text(world, 1, &parts).await;
}

#[then("the trainer says that there are too few samples and advises random practice first")]
fn too_few(world: &mut TypingWorld) {
    let too_few = json!({ "state": "too_few", "spots": [] });
    assert_eq!(world.practice.mistakes(), &too_few);
}

#[then("the trainer says that this group has no weak spot now")]
fn no_weak_spot(world: &mut TypingWorld) {
    let none = json!({ "state": "none", "spots": [] });
    assert_eq!(world.practice.mistakes(), &none);
}

#[then("no text is made")]
async fn cannot_start(world: &mut TypingWorld) {
    let (status, answer) = refusal(world).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("no weak spot"));
}

#[given("the report lists the combination \"th\"")]
async fn lists_th(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("the", "the", 5), ("the", "txe", 5)]).await;
}

#[given("the report lists the combinations \"th\" and \"ou\"")]
async fn lists_two(world: &mut TypingWorld) {
    open_trainer(world).await;
    let parts = [
        ("th", "th", 5),
        ("th", "xh", 5),
        ("ou", "ou", 6),
        ("ou", "xu", 4),
    ];
    finish_text(world, 1, &parts).await;
}

/// The listed combinations as the page sends them.
async fn listed(world: &TypingWorld) -> Vec<Value> {
    let report = report_of_all(world).await;
    let listed = report["combinations"]["spots"].as_array().unwrap().iter();
    listed
        .map(|spot| json!({ "what": spot["what"], "name": spot["name"] }))
        .collect()
}

#[when("the user starts the lesson of it")]
async fn starts_it(world: &mut TypingWorld) {
    let mut spots = listed(world).await;
    spots.retain(|spot| spot["name"] == "th");
    begin_lesson(world, &lesson_of(&[spots[0]["name"].as_str().unwrap()])).await;
}

#[when("the user asks to practise the weak spots")]
async fn starts_all(world: &mut TypingWorld) {
    let spots = listed(world).await;
    begin_ladder(world, json!({ "spots": spots })).await;
}

async fn assert_shown(world: &TypingWorld, names: &[&str]) {
    assert_eq!(world.practice.ladder.names(), names);
    let path = format!("/api/tests/{}/results", world.id);
    let (status, _) = call(world, Method::GET, &path, &Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[then("the lesson of \"th\" is shown and its clock waits")]
async fn th_is_shown(world: &mut TypingWorld) {
    assert_shown(world, &["th"]).await;
    assert!(world.test.iter().all(|word| word == "th" || word == "ht"));
}

#[then("practice of \"th\" and \"ou\" is shown and its clock waits")]
async fn both_are_shown(world: &mut TypingWorld) {
    assert_shown(world, &["th", "ou"]).await;
}

#[given("the user started the lesson of the letter \"b\" from the report")]
async fn b_from_the_report(world: &mut TypingWorld) {
    open_trainer(world).await;
    mistype_r_and_b(world).await;
    begin_lesson(world, &lesson_of(&["b"])).await;
}

#[when("the user types its first line well")]
async fn first_line_well(world: &mut TypingWorld) {
    assert_eq!(world.practice.ladder.line(0), ("b", "keys"));
    type_line(world, Typed::Well).await;
}

#[then("a later line is of the step \"combinations\" of \"b\"")]
fn later_line(world: &mut TypingWorld) {
    assert_eq!(world.practice.ladder.last_line(), ("b", "combinations"));
}
