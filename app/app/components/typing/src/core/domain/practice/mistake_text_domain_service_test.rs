use super::{MistakeTextDomainService, PracticeError, PracticeKindEnum, RandomOrderDomainService};
use crate::lib_test::{catalogue, practice};

/// The words of a test of 60 seconds.
const COUNT: usize = 300;
/// How many texts are enough to see how often each mistake comes.
const TEXTS: u64 = 20;
/// The longest warm-up.
const WARM_UP: usize = 20;
const WORDS: [&str; 12] = [
    "river", "table", "Robin", "music", "fast", "stared", "vex", "moon", "station", "nothing",
    "children", "smoke",
];

fn write_from(
    list: &[&str],
    kind: PracticeKindEnum,
    chosen: &[&str],
) -> Result<Vec<String>, PracticeError> {
    write_seeded(1, list, kind, chosen)
}

fn write_seeded(
    seed: u64,
    list: &[&str],
    kind: PracticeKindEnum,
    chosen: &[&str],
) -> Result<Vec<String>, PracticeError> {
    let group = if kind == PracticeKindEnum::Combinations {
        "3"
    } else {
        "all"
    };
    let choice = practice(kind, group, chosen).by_mistakes();
    let mut order = RandomOrderDomainService::new(seed);
    let text = MistakeTextDomainService::write(&catalogue(list), &choice, COUNT, &mut order)?;
    Ok(text.words().to_vec())
}

fn write(kind: PracticeKindEnum, chosen: &[&str]) -> Vec<String> {
    let text = write_from(&WORDS, kind, chosen).unwrap();
    assert_eq!(text.len(), COUNT);
    text
}

fn holding(words: &[String], spot: &str) -> usize {
    words.iter().filter(|word| word.contains(spot)).count()
}

/// Whether one word of every pair holds a spot and the other none.
fn half_hold(words: &[String], spots: &[&str]) -> bool {
    let holds = |word: &String| spots.iter().any(|spot| word.contains(spot));
    words
        .chunks(2)
        .all(|pair| holds(&pair[0]) != holds(&pair[1]))
}

fn none_follows_itself(words: &[String]) -> bool {
    words.windows(2).all(|pair| pair[0] != pair[1])
}

#[test]
fn letters() {
    let text = write(PracticeKindEnum::Letters, &["r", "b"]);

    let (warm_up, words) = text.split_at(WARM_UP);
    let of_the_mistakes = |group: &String| group.chars().all(|letter| "rb".contains(letter));
    assert!(warm_up.iter().all(of_the_mistakes));
    assert!(half_hold(words, &["r", "b"]));
    assert!(none_follows_itself(words));
}

#[test]
fn combinations() {
    let text = write(PracticeKindEnum::Combinations, &["ing", "th"]);

    let (warm_up, words) = text.split_at(WARM_UP);
    assert!(warm_up.iter().all(|group| group == "ing" || group == "th"));
    assert!(half_hold(words, &["ing", "th"]));
}

#[test]
fn words_have_no_warm_up_and_the_worst_comes_most_often() {
    let spots = ["river", "moon", "vex"];

    let text = write(PracticeKindEnum::Words, &spots);

    assert!(half_hold(&text, &spots));
    assert!(none_follows_itself(&text));
    let texts: Vec<String> = (1..=TEXTS)
        .flat_map(|seed| write_seeded(seed, &WORDS, PracticeKindEnum::Words, &spots).unwrap())
        .collect();
    let [worst, second, third] = spots.map(|spot| holding(&texts, spot));
    assert_eq!(worst + second + third, 3_000);
    assert!((1_400..=1_600).contains(&worst), "{worst}");
    assert!((900..=1_100).contains(&second), "{second}");
    assert!((400..=600).contains(&third), "{third}");
}

#[test]
fn symbols() {
    let text = write(PracticeKindEnum::Symbols, &["{", "@"]);

    let (warm_up, words) = text.split_at(WARM_UP);
    let of_the_mistakes = |group: &String| group.chars().all(|sign| "{}@".contains(sign));
    assert!(warm_up.iter().all(of_the_mistakes));
    assert!(half_hold(words, &["{", "@"]));
    let plain = |word: &&String| !word.contains(['{', '@']);
    let is_word = |word: &String| word.chars().all(char::is_lowercase);
    assert!(words.iter().filter(plain).all(is_word));
}

#[test]
fn numbers_hold_the_mistake_once_beside_other_digits() {
    let text = write(PracticeKindEnum::Numbers, &["7"]);

    assert!(half_hold(&text, &["7"]));
    assert!(none_follows_itself(&text));
    let with: Vec<&String> = text.iter().filter(|number| number.contains('7')).collect();
    assert!(with.iter().all(|number| (2..=4).contains(&number.len())));
    assert!(with.iter().all(|number| number.matches('7').count() == 1));
    assert!(with.iter().any(|number| number.starts_with('7')));
    assert!(with.iter().any(|number| number.ends_with('7')));
    assert!(text.iter().any(|number| number.len() == 1));
}

#[test]
fn with_every_digit_a_mistake_the_other_numbers_hold_any() {
    let digits = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

    assert!(none_follows_itself(&write(
        PracticeKindEnum::Numbers,
        &digits
    )));
}

#[test]
fn words_with_a_mistake_fill_in_when_the_list_has_no_other() {
    let text = write_from(&["tea", "seat"], PracticeKindEnum::Letters, &["e"]).unwrap();
    assert!(none_follows_itself(&text[WARM_UP..]));
    assert!(half_hold(&text[WARM_UP..], &["s"]));

    let text = write_from(&["tea"], PracticeKindEnum::Words, &["tea"]).unwrap();
    assert!(text.iter().all(|word| word == "tea"));
}

#[test]
fn only_what_the_list_holds_can_be_a_mistake() {
    for (kind, item) in [
        (PracticeKindEnum::Letters, "q"),
        (PracticeKindEnum::Letters, "st"),
        (PracticeKindEnum::Letters, "7"),
        (PracticeKindEnum::Combinations, "xq"),
        (PracticeKindEnum::Combinations, "s"),
        (PracticeKindEnum::Combinations, "childre"),
        (PracticeKindEnum::Words, "riv"),
        (PracticeKindEnum::Numbers, "77"),
        (PracticeKindEnum::Numbers, "r"),
        (PracticeKindEnum::Symbols, "7"),
        (PracticeKindEnum::Symbols, "—"),
    ] {
        let refused = PracticeError::NotInWords {
            item: item.to_owned(),
        };
        assert_eq!(write_from(&WORDS, kind, &[item]), Err(refused));
    }
}
