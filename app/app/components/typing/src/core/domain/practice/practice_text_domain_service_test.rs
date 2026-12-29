use super::{
    PracticeCatalogueValueObject, PracticeChoiceValueObject, PracticeError,
    PracticeTextDomainService, RandomOrderDomainService,
};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::word_list_value_object::WordListValueObject;
use crate::lib_test::practice;

/// The words of a test of 60 seconds.
const COUNT: usize = 300;
/// The longest warm-up; a fifth of the text is longer.
const WARM_UP: usize = 20;
const LETTER_GROUP: usize = 4;
/// The length of the made-up words.
const WORD_LENGTH: usize = 3;

const WORDS: [&str; 12] = [
    "river", "table", "Robin", "music", "fast", "stared", "vex", "moon", "station", "nothing",
    "children", "remember",
];

fn write_from(list: &[String], choice: &PracticeChoiceValueObject, count: usize) -> Vec<String> {
    let list = WordListValueObject::from_entries(list.iter().map(String::as_str)).unwrap();
    let catalogue = PracticeCatalogueValueObject::from_list(&list);
    let mut order = RandomOrderDomainService::new(1);
    PracticeTextDomainService::write(&catalogue, choice, count, &mut order)
        .unwrap()
        .words()
        .to_vec()
}

fn write(kind: PracticeKindEnum, group: &str, chosen: &[&str]) -> Vec<String> {
    let text = write_from(
        &WORDS.map(str::to_owned),
        &practice(kind, group, chosen),
        COUNT,
    );
    assert_eq!(text.len(), COUNT);
    text
}

fn made_of(word: &str, letters: &str) -> bool {
    word.chars().all(|held| letters.contains(held))
}

fn is_warm_up(groups: &[String], letters: &str) -> bool {
    groups
        .iter()
        .all(|group| group.len() == LETTER_GROUP && made_of(group, letters))
}

/// All words of three of these letters.
fn words_of_three(letters: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    for _ in 0..WORD_LENGTH {
        words = words
            .iter()
            .flat_map(|word| letters.chars().map(move |letter| format!("{word}{letter}")))
            .collect();
    }
    words
}

#[test]
fn chosen_letters() {
    let text = write(PracticeKindEnum::Letters, "all", &["r", "b"]);

    let (warm_up, words) = text.split_at(WARM_UP);
    assert!(is_warm_up(warm_up, "rb"));
    assert!(words.iter().all(|word| word.contains(['r', 'b'])));
    assert!(words.iter().all(|word| word.len() > LETTER_GROUP));
}

#[test]
fn combinations_of_a_group() {
    let list = WordListValueObject::from_entries(WORDS).unwrap();
    let catalogue = PracticeCatalogueValueObject::from_list(&list);
    let group = practice(PracticeKindEnum::Combinations, "3", &[]);
    let (trained, _) = catalogue.find(&group).unwrap();

    let text = write(PracticeKindEnum::Combinations, "3", &[]);

    let (warm_up, words) = text.split_at(WARM_UP);
    assert!(warm_up.iter().all(|item| trained.contains(item)));
    let holds_one = |word: &String| trained.iter().any(|item| word.contains(item));
    assert!(words.iter().all(holds_one));
    assert!(words.iter().any(|word| word.len() > 3));
}

#[test]
fn left_hand() {
    let mut list = words_of_three("qwert");
    list.push("moon".to_owned());
    list.push("sty".to_owned());

    let text = write_from(
        &list,
        &practice(PracticeKindEnum::Letters, "left-hand", &[]),
        COUNT,
    );

    assert!(is_warm_up(&text[..WARM_UP], "qwertasdfgzxcvb"));
    assert!(text.iter().all(|word| made_of(word, "qwertasdfgzxcvb")));
}

#[test]
fn bottom_row() {
    let mut list: Vec<String> = words_of_three("aeiou")
        .into_iter()
        .map(|word| word + "mn")
        .collect();
    list.push("sadness".to_owned());

    let text = write_from(
        &list,
        &practice(PracticeKindEnum::Letters, "bottom-row", &[]),
        COUNT,
    );

    assert!(is_warm_up(&text[..WARM_UP], "zxcvbnm"));
    assert!(text[WARM_UP..].iter().all(|word| word.ends_with("mn")));
}

#[test]
fn long_words() {
    let text = write(PracticeKindEnum::Words, "long", &[]);

    assert!(text.iter().all(|word| word.len() >= 8));
    assert!(text.windows(2).all(|pair| pair[0] != pair[1]));
}

#[test]
fn numbers_of_the_left_hand() {
    let text = write(PracticeKindEnum::Numbers, "left-hand", &[]);

    assert!(text.iter().all(|number| made_of(number, "12345")));
}

#[test]
fn brackets() {
    let text = write(PracticeKindEnum::Symbols, "brackets", &[]);

    let (warm_up, words) = text.split_at(WARM_UP);
    assert!(is_warm_up(warm_up, "()[]{}<>"));
    let pairs = ["()", "[]", "{}", "<>"];
    assert!(words.iter().all(|word| {
        pairs.iter().any(|pair| {
            word.starts_with(&pair[..1])
                && word.ends_with(&pair[1..])
                && word[1..word.len() - 1].chars().all(char::is_lowercase)
                && word.len() > 2
        })
    }));
}

fn with_capitals(kind: PracticeKindEnum, group: &str) -> Vec<String> {
    let choice = PracticeChoiceValueObject::new(kind, group.to_owned(), Vec::new(), true).unwrap();
    write_from(&WORDS.map(str::to_owned), &choice, COUNT)
}

fn begins_with_a_capital(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
}

#[test]
fn capitals_on() {
    for (kind, group) in [
        (PracticeKindEnum::Words, "all"),
        (PracticeKindEnum::Letters, "all"),
        (PracticeKindEnum::Combinations, "3"),
    ] {
        let text = with_capitals(kind, group);

        let capital = text
            .iter()
            .filter(|word| begins_with_a_capital(word))
            .count();
        assert!((70..=130).contains(&capital), "{group}: {capital}");
        assert!(
            text.iter()
                .all(|word| word.chars().skip(1).all(char::is_lowercase))
        );
    }
}

#[test]
fn the_warm_up_has_capitals_too() {
    let text = with_capitals(PracticeKindEnum::Letters, "all");

    let warm_up = &text[..WARM_UP];
    assert!(warm_up.iter().any(|word| begins_with_a_capital(word)));
    assert!(!warm_up.iter().all(|word| begins_with_a_capital(word)));
}

#[test]
fn without_capitals_every_word_is_in_small_letters() {
    let text = write(PracticeKindEnum::Words, "all", &[]);

    assert!(text.concat().chars().all(char::is_lowercase));
}

#[test]
fn a_short_text_has_a_fifth_of_warm_up() {
    let text = write_from(
        &WORDS.map(str::to_owned),
        &practice(PracticeKindEnum::Letters, "all", &["m"]),
        50,
    );

    assert_eq!(text.iter().filter(|word| *word == "mmmm").count(), 10);
}

#[test]
fn an_only_word_comes_again_and_again_and_no_word_gives_no_text() {
    let list = ["tea".to_owned()];
    let text = write_from(&list, &practice(PracticeKindEnum::Words, "all", &[]), 3);
    assert_eq!(text, ["tea", "tea", "tea"]);

    let list = WordListValueObject::from_entries(["tea"]).unwrap();
    let refused = PracticeTextDomainService::write(
        &PracticeCatalogueValueObject::from_list(&list),
        &practice(PracticeKindEnum::Words, "long", &[]),
        3,
        &mut RandomOrderDomainService::new(1),
    );
    assert_eq!(refused, Err(PracticeError::NoWord));
}
