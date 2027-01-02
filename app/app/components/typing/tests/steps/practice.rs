use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::typed_text::{open_trainer, read};
use super::typing_test::{begin, call, send_keys};
use super::word_list::{built_in, made_up, read_new_test};
use crate::TypingWorld;
use crate::support::practice_wish::NamedChoice;

const SECONDS: u32 = 60;
/// A minute has 300 words; a fifth of them is more than the longest warm-up.
pub(super) const WARM_UP: usize = 20;
const WORDS_OF_A_MINUTE: usize = 300;
const GROUP_LENGTH: usize = 4;
const LEFT_HAND: &str = "qwertasdfgzxcvb";
const BOTTOM_ROW: &str = "zxcvbnm";
const BRACKETS: &str = "()[]{}<>";
const LONG: usize = 8;
/// The combinations of one length that are offered.
pub(super) const OFFERED: usize = 48;

/// The letters or symbols of a warm-up by their name in the scenarios.
#[derive(Debug, Clone, Copy)]
struct Trained(&'static str);

impl FromStr for Trained {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "brackets" => Ok(Self(BRACKETS)),
            "bottom-row letters" => Ok(Self(BOTTOM_ROW)),
            "\"r\" and \"b\"" => Ok(Self("rb")),
            other => Err(format!("no letters are named {other}")),
        }
    }
}

fn made_of(word: &str, letters: &str) -> bool {
    word.chars().all(|letter| letters.contains(letter))
}

/// Shows the user a text of the chosen practice.
pub(super) async fn begin_practice(world: &mut TypingWorld) {
    let wish = json!({ "seconds": SECONDS, "practice": world.practice.choice });
    begin(world, "/api/timed-tests", &wish).await;
}

/// Opens the trainer and reads what it offers.
pub(super) async fn open(world: &mut TypingWorld) {
    open_trainer(world).await;
    world.practice.groups = read(world, "/api/practice").await;
    if world.practice.is_by_mistakes() {
        world.practice.mistakes = read(world, "/api/practice/mistakes").await;
    }
}

pub(super) async fn refusal(world: &TypingWorld) -> (StatusCode, Value) {
    let wish = json!({ "seconds": SECONDS, "practice": world.practice.choice });
    call(world, Method::POST, "/api/timed-tests", &wish).await
}

#[given("the user's own word list holds no long word")]
fn no_long_word(world: &mut TypingWorld) {
    world.list = built_in();
    world.list.retain(|word| word.len() < LONG);
}

#[given("the list has at least 100 words of left-hand letters only")]
fn left_hand_words(world: &mut TypingWorld) {
    world.list = built_in();
}

#[given("the list has no word of bottom-row letters only")]
fn no_bottom_row_word(world: &mut TypingWorld) {
    world.list = built_in();
    world.list.retain(|word| !made_of(word, BOTTOM_ROW));
}

#[given("the user turned capital letters on")]
fn capitals_on(world: &mut TypingWorld) {
    world.practice.capitals = true;
}

#[given(regex = "^the user chose (.+)$")]
fn chose(world: &mut TypingWorld, named: NamedChoice) {
    world.practice.choose(named);
}

#[given("the user practised some words")]
async fn practised(world: &mut TypingWorld) {
    world.list = made_up(1_000);
    world.practice.choose("words".parse().unwrap());
    open(world).await;
    begin_practice(world).await;
    world.typist.letter(0, true);
    send_keys(world).await;
    world.recent.clone_from(&world.test);
}

#[when(regex = "^the user chooses (.+)$")]
async fn chooses(world: &mut TypingWorld, named: NamedChoice) {
    world.practice.choose(named);
    open(world).await;
}

#[when("practice starts")]
async fn practice_starts(world: &mut TypingWorld) {
    open(world).await;
    begin_practice(world).await;
}

#[when("a normal test starts")]
async fn normal_test(world: &mut TypingWorld) {
    read_new_test(world).await;
}

#[then("the trainer says that the list has no such word")]
fn no_such_word(world: &mut TypingWorld) {
    assert_eq!(world.practice.group()["available"], json!(false));
}

#[then("no practice can be started from that group")]
async fn cannot_start(world: &mut TypingWorld) {
    let reason = json!({ "message": "the word list has no such word" });
    assert_eq!(refusal(world).await, (StatusCode::BAD_REQUEST, reason));
}

#[then("every word of the text has 8 letters or more")]
fn long_words(world: &mut TypingWorld) {
    assert_eq!(world.test.len(), WORDS_OF_A_MINUTE);
    assert!(world.test.iter().all(|word| word.chars().count() >= LONG));
}

#[then(
    "the 48 combinations of 4 letters held by the most words are shown, the most frequent first"
)]
fn most_frequent(world: &mut TypingWorld) {
    let mut holders: BTreeMap<&str, usize> = BTreeMap::new();
    for word in &world.list {
        let held: BTreeSet<&str> = (4..=word.len()).map(|end| &word[end - 4..end]).collect();
        for combination in held {
            *holders.entry(combination).or_default() += 1;
        }
    }
    let shown = world.practice.items();
    let counts: Vec<usize> = shown
        .iter()
        .filter_map(|item| holders.remove(item.as_str()))
        .collect();

    assert_eq!(counts.len(), OFFERED);
    assert!(counts.is_sorted_by(|one, next| one >= next), "{counts:?}");
    let fewest = counts[OFFERED - 1];
    assert!(holders.values().all(|others| *others <= fewest));
}

#[then(
    expr = "48 combinations of 2 letters are shown and the first three are {string}, {string} and {string}"
)]
fn first_three(world: &mut TypingWorld, first: String, second: String, third: String) {
    let shown = world.practice.items();
    assert_eq!(shown.len(), OFFERED);
    assert!(shown.iter().all(|item| item.len() == 2), "{shown:?}");
    assert_eq!(shown[..3], [first, second, third]);
}

#[then("the text holds only numbers of the digits 1 to 5")]
fn left_hand_numbers(world: &mut TypingWorld) {
    assert_eq!(world.test.len(), WORDS_OF_A_MINUTE);
    for number in &world.test {
        assert!((1..=4).contains(&number.len()), "{number}");
        assert!(made_of(number, "12345"), "{number}");
    }
}

#[then(regex = "^the text begins with groups of only (.+)$")]
fn warm_up(world: &mut TypingWorld, trained: Trained) {
    for group in &world.test[..WARM_UP] {
        assert_eq!(group.chars().count(), GROUP_LENGTH, "{group}");
        assert!(made_of(group, trained.0), "{group}");
    }
}

#[then("every later word stands inside a pair of brackets")]
fn inside_brackets(world: &mut TypingWorld) {
    let pairs = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];
    for word in &world.test[WARM_UP..] {
        let inside = pairs
            .iter()
            .find_map(|&(open, close)| word.strip_prefix(open)?.strip_suffix(close));
        assert!(
            inside.is_some_and(|inside| world.list.iter().any(|listed| listed == inside)),
            "{word}"
        );
    }
}

#[then("the text begins with combinations of that group")]
fn combinations_first(world: &mut TypingWorld) {
    let items = world.practice.items();
    let foreign = world.test[..WARM_UP]
        .iter()
        .find(|word| !items.contains(word));
    assert_eq!(foreign, None);
}

fn assert_later_words_hold(world: &TypingWorld, items: &[String]) {
    let foreign = world.test[WARM_UP..]
        .iter()
        .find(|word| !items.iter().any(|item| word.contains(item.as_str())));
    assert_eq!(foreign, None);
    assert!(world.test[WARM_UP..].iter().all(|w| world.list.contains(w)));
}

#[then("every later word holds one of them")]
fn holds_a_combination(world: &mut TypingWorld) {
    assert_later_words_hold(world, &world.practice.items());
}

#[then(regex = "^every later word holds \"(.)\" or \"(.)\"$")]
fn holds_a_letter(world: &mut TypingWorld, one: String, other: String) {
    assert_later_words_hold(world, &[one, other]);
}

#[then("every letter of the text belongs to the left hand")]
fn left_hand_only(world: &mut TypingWorld) {
    let foreign = world.test.iter().find(|word| !made_of(word, LEFT_HAND));
    assert_eq!(foreign, None);
}

/// The letters of the bottom row in a word, multiplied so that words of any length compare whole.
fn share(word: &str) -> usize {
    let own = word.chars().filter(|&held| BOTTOM_ROW.contains(held));
    own.count() * 27_720 / word.len()
}

#[then("the later words are those with the largest share of bottom-row letters")]
fn largest_share(world: &mut TypingWorld) {
    let used: BTreeSet<&String> = world.test[WARM_UP..].iter().collect();
    let smallest = used.iter().map(|word| share(word)).min().unwrap();
    let left = world.list.iter().filter(|word| !used.contains(word));

    assert!(
        left.map(|word| share(word))
            .all(|unused| unused <= smallest)
    );
}

fn begins_with_a_capital(word: &str) -> bool {
    word.starts_with(|first: char| first.is_uppercase())
}

#[then("about a third of the words begin with a capital letter")]
fn a_third(world: &mut TypingWorld) {
    let capitals = world.test.iter().filter(|word| begins_with_a_capital(word));
    let of_ten = capitals.count() * 10 / world.test.len();
    assert!((2..=4).contains(&of_ten), "{of_ten} of 10");
}

#[then("the others hold none")]
fn others_small(world: &mut TypingWorld) {
    for word in &world.test {
        let rest = &word[usize::from(begins_with_a_capital(word))..];
        assert!(!rest.contains(char::is_uppercase), "{word}");
    }
}

#[then("no capital letters can be had for them")]
async fn no_capitals_offered(world: &mut TypingWorld) {
    let reason = json!({ "message": "numbers and symbols have no capital letters" });
    assert_eq!(world.practice.choice["capitals"], json!(true));
    assert_eq!(refusal(world).await, (StatusCode::BAD_REQUEST, reason));
}

#[then("the words of the text hold no capital letter")]
async fn no_capital(world: &mut TypingWorld) {
    world.practice.choice["capitals"] = json!(false);
    begin_practice(world).await;
    assert!(!world.test.concat().contains(char::is_uppercase));
}

#[then("these words may be in it")]
fn practised_words_again(world: &mut TypingWorld) {
    assert!(world.test.iter().any(|word| world.recent.contains(word)));
}
