//! What the lines of every step hold.

use cucumber::{given, then, when};

use super::ladder_typing::{Typed, begin_ladder, named_spots, reach, type_line};
use crate::TypingWorld;
use crate::steps::typed_text::{finish_text, open_trainer};

#[given("the user often types \"n\" for \"b\"")]
async fn n_for_b(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("b", "b", 16), ("b", "n", 4)]).await;
}

#[given(expr = "the trained mistake is {string}")]
async fn trained(world: &mut TypingWorld, name: String) {
    open_trainer(world).await;
    begin_ladder(world, named_spots(&[name.as_str()])).await;
}

#[when("practice of \"b\" goes through its steps")]
async fn b_goes_through(world: &mut TypingWorld) {
    begin_ladder(world, named_spots(&["b"])).await;
    goes_through(world).await;
}

#[when("its practice goes through its steps")]
async fn goes_through(world: &mut TypingWorld) {
    let name = world.practice.ladder.names()[0].to_owned();
    reach(world, &name, "mixed").await;
    type_line(world, Typed::Well).await;
}

/// Every word of the typed lines of a step.
fn words_of(world: &TypingWorld, step: &str) -> Vec<String> {
    let words = world.practice.ladder.typed_of(step).concat();
    assert!(!words.is_empty(), "{step}");
    words
}

fn is_listed_with(world: &TypingWorld, item: &String, part: &str) -> bool {
    item.contains(part) && world.list.contains(item)
}

#[then(
    "the lines hold groups of only \"b\" and \"n\", then combinations with \"b\", then words with \"b\""
)]
fn steps_of_b(world: &mut TypingWorld) {
    let only_both = |group: &String| group.chars().all(|letter| "bn".contains(letter));
    let [keys, pairs, words] = ["keys", "combinations", "words"].map(|step| words_of(world, step));
    assert!(keys.iter().all(only_both), "{keys:?}");
    assert!(keys.concat().contains('b') && keys.concat().contains('n'));
    assert!(
        pairs
            .iter()
            .all(|pair| pair.len() == 2 && pair.contains('b'))
    );
    assert!(words.iter().all(|word| is_listed_with(world, word, "b")));
}

#[then(
    "the lines hold \"ob\" and \"bo\", then combinations of 3 letters with \"ob\", then words with \"ob\""
)]
fn steps_of_ob(world: &mut TypingWorld) {
    let [keys, longer, words] = ["keys", "combinations", "words"].map(|step| words_of(world, step));
    for turned in ["ob", "bo"] {
        assert!(keys.iter().any(|group| group == turned));
    }
    assert!(keys.iter().all(|group| group == "ob" || group == "bo"));
    let in_a_word = |part: &String| world.list.iter().any(|word| word.contains(part.as_str()));
    assert!(
        longer
            .iter()
            .all(|part| part.len() == 3 && part.contains("ob") && in_a_word(part))
    );
    assert!(words.iter().all(|word| is_listed_with(world, word, "ob")));
}

#[then(expr = "in the line of the last step every other word holds {string}")]
fn every_other(world: &mut TypingWorld, name: String) {
    let is_held = move |word: &String| word.contains(&name);
    for line in world.practice.ladder.typed_of("mixed") {
        for (at, word) in line.iter().enumerate() {
            assert_eq!(is_held(word), at % 2 == 0, "{line:?}");
        }
    }
    assert!(words_of(world, "mixed").len() > 2);
}

fn share_a_piece(word: &str, other: &str) -> bool {
    (3..=word.len()).any(|end| other.contains(&word[end - 3..end]))
}

#[then(
    "the lines hold its pieces of 3 letters, then longer pieces, then the word beside words that share a piece"
)]
fn steps_of_probably(world: &mut TypingWorld) {
    let [first, longer, words] =
        ["keys", "combinations", "words"].map(|step| words_of(world, step));
    assert!(
        first
            .iter()
            .all(|piece| piece.len() == 3 && "probably".contains(piece.as_str()))
    );
    assert!(
        longer
            .iter()
            .all(|piece| piece.len() > 3 && "probably".contains(piece.as_str()))
    );
    let (whole, near): (Vec<&String>, Vec<&String>) =
        words.iter().partition(|word| *word == "probably");
    assert!(!whole.is_empty() && !near.is_empty());
    assert!(near.iter().all(|word| share_a_piece("probably", word)));
}

#[then("in the line of the last step every third word is \"probably\"")]
fn every_third(world: &mut TypingWorld) {
    for line in world.practice.ladder.typed_of("mixed") {
        for (at, word) in line.iter().enumerate() {
            assert_eq!(word == "probably", at % 3 == 0, "{line:?}");
        }
    }
    assert!(words_of(world, "mixed").len() > 3);
}

#[then("every line holds only digits, each group or number of the first three steps with a \"7\"")]
fn steps_of_seven(world: &mut TypingWorld) {
    assert!(
        world
            .test
            .concat()
            .chars()
            .all(|digit| digit.is_ascii_digit())
    );
    for step in ["keys", "combinations", "words"] {
        assert!(
            words_of(world, step)
                .iter()
                .all(|number| number.contains('7'))
        );
    }
}

#[then("the first line holds only symbols and the later ones words inside a pair of braces")]
fn steps_of_a_brace(world: &mut TypingWorld) {
    let signs = words_of(world, "keys").concat();
    assert!(signs.chars().all(|sign| sign.is_ascii_punctuation()) && signs.contains("{}"));
    for step in ["combinations", "words"] {
        for word in words_of(world, step) {
            let inside = word
                .strip_prefix('{')
                .and_then(|rest| rest.strip_suffix('}'));
            assert!(
                world
                    .list
                    .iter()
                    .any(|listed| Some(listed.as_str()) == inside),
                "{word}"
            );
        }
    }
}
