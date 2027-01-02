use super::{LayoutEnum, PracticeError, PracticeKindEnum};
use crate::lib_test::{catalogue, practice};

fn trained(kind: PracticeKindEnum, group: &str) -> String {
    let choice = practice(kind, group, &[]);
    catalogue(&["station"]).find(&choice).unwrap().0.concat()
}

#[test]
fn the_words_are_in_small_letters_and_each_is_there_once() {
    let choice = practice(PracticeKindEnum::Words, "all", &[]);

    let (_, words) = catalogue(&["The", "the", "Act"]).find(&choice).unwrap();

    assert_eq!(words, ["act", "the"]);
}

#[test]
fn groups_of_combinations_have_two_to_five_letters() {
    for (size, first) in [("2", "at"), ("3", "ati"), ("4", "atio"), ("5", "ation")] {
        let found = trained(PracticeKindEnum::Combinations, size);
        assert!(found.starts_with(first), "{size}: {found}");
    }
}

#[test]
fn words_are_short_up_to_four_letters_and_long_from_eight() {
    let list = catalogue(&["a", "four", "fives", "sevenly", "eighteen"]);
    let words = |group| {
        let choice = practice(PracticeKindEnum::Words, group, &[]);
        list.find(&choice).unwrap().1
    };

    assert_eq!(words("short"), ["a", "four"]);
    assert_eq!(words("medium"), ["fives", "sevenly"]);
    assert_eq!(words("long"), ["eighteen"]);
}

#[test]
fn rows_and_hands_share_out_every_letter() {
    let letters = |group| trained(PracticeKindEnum::Letters, group);
    let sorted = |text: String| {
        let mut letters: Vec<char> = text.chars().collect();
        letters.sort_unstable();
        letters
    };

    let rows = letters("top-row") + &letters("home-row") + &letters("bottom-row");
    let hands = letters("left-hand") + &letters("right-hand");

    assert_eq!(sorted(rows), sorted(hands));
    assert_eq!(sorted(letters("all")), ('a'..='z').collect::<Vec<char>>());
}

#[test]
fn the_groups_of_symbols_hold_every_symbol_of_the_keyboard() {
    let symbols = |group| trained(PracticeKindEnum::Symbols, group);

    let all = symbols("all");
    let parts = symbols("punctuation") + &symbols("brackets") + &symbols("signs");

    assert_eq!(all, parts);
    let mut held: Vec<char> = all.chars().collect();
    held.sort_unstable();
    let keyboard: Vec<char> = ('!'..='~').filter(char::is_ascii_punctuation).collect();
    assert_eq!(held, keyboard);
}

#[test]
fn an_unknown_group_and_a_group_without_words_are_refused() {
    let list = catalogue(&["tea"]);
    let refused = |kind, group| list.find(&practice(kind, group, &[])).unwrap_err();

    assert_eq!(
        refused(PracticeKindEnum::Words, "home-row"),
        PracticeError::UnknownGroup {
            group: "home-row".to_owned()
        }
    );
    assert_eq!(
        refused(PracticeKindEnum::Words, "long"),
        PracticeError::NoWord
    );
    assert_eq!(
        refused(PracticeKindEnum::Combinations, "5"),
        PracticeError::NoWord
    );
}

#[test]
fn the_signs_of_a_kind_and_the_words() {
    let catalogue = crate::lib_test::catalogue(&["Tea", "seat"]);

    let digits = catalogue.signs(PracticeKindEnum::Numbers);

    assert_eq!(digits.concat(), "1234567890");
    assert_eq!(catalogue.words(), ["seat", "tea"]);
}

#[test]
fn the_whole_list_follows_the_words_of_a_group() {
    let catalogue = crate::lib_test::catalogue(&["tea", "eighteen"]);
    let lists = |id| catalogue.word_lists(PracticeKindEnum::Words, id, LayoutEnum::Qwerty);

    assert_eq!(lists("long"), [vec!["eighteen"], vec!["eighteen", "tea"]]);
    assert_eq!(lists("other"), [vec!["eighteen", "tea"]]);
}

#[test]
fn the_groups_of_letters_follow_the_layout_and_the_others_do_not() {
    let catalogue = crate::lib_test::catalogue(&["tea", "ten", "sad"]);
    let items = |kind, id, layout| catalogue.named(kind, id, layout).unwrap().items().concat();

    let home_row = |layout| items(PracticeKindEnum::Letters, "home-row", layout);
    assert_eq!(home_row(LayoutEnum::Qwerty), "asdfghjkl");
    assert_eq!(home_row(LayoutEnum::Dvorak), "aoeuidhtns");
    let left_hand = |layout| items(PracticeKindEnum::Numbers, "left-hand", layout);
    assert_eq!(left_hand(LayoutEnum::Dvorak), "12345");

    let words = catalogue.word_lists(PracticeKindEnum::Letters, "home-row", LayoutEnum::Dvorak);
    assert_eq!(words[0], ["sad", "tea", "ten"]);
}
