use super::{
    LadderStepEnum, LadderTextDomainService, RandomOrderDomainService, SpotKeyValueObject,
    WeakSpotTotalsValueObject,
};
use crate::core::domain::ladder::lesson_mark_value_object::LessonMarkValueObject;
use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::word_list_value_object::WordListValueObject;
use crate::lib_test::{built_in, catalogue, catalogue_by_frequency, presses, spot, start_of_text};

const STEPS: [LadderStepEnum; 4] = [
    LadderStepEnum::Keys,
    LadderStepEnum::Combinations,
    LadderStepEnum::Words,
    LadderStepEnum::Mixed,
];
const WIDTH: usize = 44;
/// How many texts show what random order can do.
const SEEDS: u64 = 30;
const WORDS: [&str; 20] = [
    "about",
    "able",
    "best",
    "number",
    "table",
    "job",
    "problem",
    "object",
    "robot",
    "probably",
    "improbable",
    "possibly",
    "time",
    "each",
    "the",
    "music",
    "river",
    "nine",
    "seven",
    "moon",
];

/// The totals of a user who typed "n" for "b" twice and "e" for "b" once.
fn mixing_up(list: &[&str]) -> WeakSpotTotalsValueObject {
    let list = WordListValueObject::from_entries(list.iter().copied()).unwrap();
    let mut totals = WeakSpotTotalsValueObject::new(&list);
    let keys = presses("b b b", "n n e", 1);
    totals.add(&start_of_text("2026-01-31", "b b b"), &keys);
    totals
}

fn lines_of(
    list: &[&str],
    kind: PracticeKindEnum,
    name: &str,
    seed: u64,
) -> [Vec<String>; STEPS.len()] {
    lines_of_a_lesson(list, None, &spot(kind, name), seed)
}

fn lines_of_a_lesson(
    list: &[&str],
    lesson: Option<&LessonMarkValueObject>,
    spot: &SpotKeyValueObject,
    seed: u64,
) -> [Vec<String>; STEPS.len()] {
    let mut order = RandomOrderDomainService::new(seed);
    let (catalogue, totals) = (catalogue(list), mixing_up(list));
    let text = LadderTextDomainService::new(&catalogue, &totals, lesson);
    STEPS.map(|step| {
        let line = text.write(spot, step, &mut order);
        assert_eq!((&line.spot, line.step), (spot, step));
        line.words
    })
}

/// Lines of the four steps with many random orders, every one of a right width.
fn all_lines(kind: PracticeKindEnum, name: &str) -> Vec<[Vec<String>; STEPS.len()]> {
    let all: Vec<_> = (0..SEEDS)
        .map(|seed| lines_of(&WORDS, kind, name, seed))
        .collect();
    assert_ne!(all[0], all[1]);
    for line in all.iter().flatten() {
        assert!(fits(line), "{line:?}");
        assert!(line.windows(2).all(|pair| pair[0] != pair[1]), "{line:?}");
    }
    all
}

fn fits(line: &[String]) -> bool {
    let places: usize = line.iter().map(|word| word.chars().count() + 1).sum();
    !line.is_empty() && places <= WIDTH
}

fn all_hold(line: &[String], part: &str) -> bool {
    line.iter().all(|word| word.contains(part))
}

/// Whether every so many words, from the first on, one matches and the others do not.
fn every(line: &[String], step: usize, matches: impl Fn(&String) -> bool) -> bool {
    line.iter()
        .enumerate()
        .all(|(at, word)| matches(word) == (at % step == 0))
}

fn are_words(line: &[String]) -> bool {
    line.iter().all(|word| WORDS.contains(&word.as_str()))
}

fn is_of(word: &str, letters: &str) -> bool {
    word.chars().all(|letter| letters.contains(letter))
}

#[test]
fn steps_of_a_letter() {
    for [keys, combinations, words, mixed] in all_lines(PracticeKindEnum::Letters, "b") {
        assert!(all_hold(&keys, "b") && all_hold(&keys, "n"));
        assert!(
            keys.iter()
                .all(|group| group.len() == 4 && is_of(group, "bn"))
        );
        assert!(all_hold(&combinations, "b"));
        assert!(combinations.iter().all(|part| part.len() == 2));
        assert!(all_hold(&words, "b") && are_words(&words));
        assert!(every(&mixed, 2, |word| word.contains('b')) && are_words(&mixed));
        assert!(mixed.len() > 2);
    }
}

#[test]
fn steps_of_a_combination() {
    for [keys, combinations, words, mixed] in all_lines(PracticeKindEnum::Combinations, "ob") {
        assert!(keys.iter().all(|part| part == "ob" || part == "bo"));
        assert!(keys.len() > 2);
        assert!(all_hold(&combinations, "ob"));
        assert!(combinations.iter().all(|part| part.len() == 3));
        assert!(all_hold(&words, "ob") && are_words(&words));
        assert!(every(&mixed, 2, |word| word.contains("ob")) && are_words(&mixed));
    }
}

#[test]
fn the_longer_pieces_of_a_combination_are_the_frequent_ones_in_text() {
    let rare: Vec<String> = ('a'..='m').map(|letter| format!("ob{letter}")).collect();
    let mut words: Vec<(&str, u64)> = rare.iter().map(|word| (word.as_str(), 1)).collect();
    words.push(("zob", 90));
    let catalogue = catalogue_by_frequency(&words);
    let totals = mixing_up(&["zob"]);
    let text = LadderTextDomainService::new(&catalogue, &totals, None);
    let ob = spot(PracticeKindEnum::Combinations, "ob");

    let lines = (0..SEEDS).flat_map(|seed| {
        let mut order = RandomOrderDomainService::new(seed);
        text.write(&ob, LadderStepEnum::Combinations, &mut order)
            .words
    });
    let pieces: Vec<String> = lines.collect();

    assert!(pieces.iter().any(|piece| piece == "zob"), "{pieces:?}");
    assert!(!pieces.iter().any(|piece| piece == "obm"), "{pieces:?}");
}

#[test]
fn every_offered_combination_of_the_built_in_list_has_words_for_every_step() {
    let catalogue = built_in();
    let totals = mixing_up(&["zob"]);
    let text = LadderTextDomainService::new(&catalogue, &totals, None);
    let mut order = RandomOrderDomainService::new(1);
    let groups = catalogue.groups().iter();
    let offered = groups
        .filter(|group| group.kind() == PracticeKindEnum::Combinations)
        .flat_map(PracticeGroupValueObject::items);

    for name in offered {
        let spot = spot(PracticeKindEnum::Combinations, name);
        let [keys, longer, words, mixed] =
            STEPS.map(|step| text.write(&spot, step, &mut order).words);

        let has_longer = catalogue
            .words()
            .iter()
            .any(|word| word.len() > name.len() && word.contains(name.as_str()));
        if has_longer {
            assert!(all_hold(&longer, name), "{name}: {longer:?}");
            assert!(longer.iter().all(|part| part.len() == name.len() + 1));
        }
        assert!(all_hold(&words, name), "{name}: {words:?}");
        assert!(words.iter().all(|word| catalogue.words().contains(word)));
        assert!(every(&mixed, 2, |word| word.contains(name.as_str())));
        assert!(
            [&keys, &longer, &words, &mixed]
                .into_iter()
                .all(|line| fits(line))
        );
    }
}

#[test]
fn steps_of_a_word() {
    for [keys, longer, words, mixed] in all_lines(PracticeKindEnum::Words, "probably") {
        assert!(
            keys.iter()
                .all(|part| part.len() == 3 && "probably".contains(part.as_str()))
        );
        assert!(longer.iter().all(|part| (4..8).contains(&part.len())));
        assert!(longer.iter().all(|part| "probably".contains(part.as_str())));
        assert!(every(&words, 2, |word| word == "probably"));
        let shares = [
            "improbable",
            "robot",
            "problem",
            "possibly",
            "able",
            "table",
            "probably",
        ];
        assert!(
            words.iter().all(|word| shares.contains(&word.as_str())),
            "{words:?}"
        );
        assert!(every(&mixed, 3, |word| word == "probably") && are_words(&mixed));
        assert!(mixed.len() > 3);
    }
}

#[test]
fn steps_of_a_digit() {
    for [keys, pairs, longer, mixed] in all_lines(PracticeKindEnum::Numbers, "7") {
        assert!(
            [&keys, &pairs, &longer, &mixed]
                .iter()
                .all(|line| is_of(&line.concat(), "1234567890"))
        );
        let mut digits: Vec<char> = keys.concat().chars().collect();
        digits.sort_unstable();
        digits.dedup();
        assert_eq!(digits.len(), 2);
        assert!(
            [&keys, &pairs, &longer]
                .iter()
                .all(|line| all_hold(line, "7"))
        );
        assert!(pairs.iter().all(|number| number.len() == 2));
        assert!(longer.iter().all(|number| (3..=4).contains(&number.len())));
        assert!(every(&mixed, 2, |number| number.contains('7')));
    }
}

#[test]
fn steps_of_a_symbol() {
    for [keys, short, words, mixed] in all_lines(PracticeKindEnum::Symbols, "{") {
        assert!(all_hold(&keys, "{}"));
        assert!(!keys.concat().contains(char::is_alphanumeric));
        assert!(
            keys.iter()
                .all(|group| group.replace("{}", "") != *group && group.len() > 2)
        );
        let carried = |word: &String| {
            let held = word
                .strip_prefix('{')
                .and_then(|rest| rest.strip_suffix('}'));
            held.is_some_and(|held| WORDS.contains(&held))
        };
        assert!(short.iter().all(carried) && words.iter().all(carried));
        assert!(short.iter().all(|word| word.len() <= 6));
        assert!(every(&mixed, 2, carried));
    }
}

#[test]
fn a_step_the_list_has_nothing_for_takes_the_nearest() {
    let letter = lines_of(&["a", "i"], PracticeKindEnum::Letters, "a", 1);
    assert!(letter[1].iter().all(|group| is_of(group, "ai")));
    assert!(letter[2].iter().all(|word| word == "a"));

    let combination = lines_of(&["job"], PracticeKindEnum::Combinations, "job", 1);
    assert!(
        combination[1]
            .iter()
            .all(|part| part == "job" || part == "boj")
    );

    let short = lines_of(&["of", "moon"], PracticeKindEnum::Words, "of", 1);
    assert!(short[0].iter().chain(&short[1]).all(|part| part == "of"));
    assert!(every(&short[2], 2, |word| word == "of"));
    let four = lines_of(&["of", "moon"], PracticeKindEnum::Words, "moon", 1);
    assert!(four[1].iter().all(|part| part == "moon"));
}

#[test]
fn width_of_a_line_with_any_word_list() {
    let endless = "x".repeat(60);
    let long = "strengthening".repeat(3);
    let lists: [(Vec<&str>, &str); 4] = [
        (vec![&endless], "x"),
        (vec![&endless, "a"], "a"),
        (vec![&long, "tea"], "e"),
        (vec![&long], "n"),
    ];
    for (list, letter) in &lists {
        for (kind, name) in [
            (PracticeKindEnum::Letters, *letter),
            (PracticeKindEnum::Words, list[0]),
            (PracticeKindEnum::Numbers, "0"),
            (PracticeKindEnum::Symbols, "-"),
            (PracticeKindEnum::Symbols, "#"),
        ] {
            for line in lines_of(list, kind, name, 1) {
                assert!(fits(&line), "{name}: {line:?}");
            }
        }
    }
}

fn mark(capitals: bool, mix: Option<&str>) -> LessonMarkValueObject {
    LessonMarkValueObject {
        capitals,
        mix: mix.map(str::to_owned),
    }
}

fn of_a_mix(list: &[&str], mix: &str, kind: PracticeKindEnum, name: &str) -> Vec<Vec<String>> {
    let mark = mark(false, Some(mix));
    let of_seed = |seed| lines_of_a_lesson(list, Some(&mark), &spot(kind, name), seed);
    let all = (0..SEEDS).map(of_seed);
    all.map(|[.., mixed]| mixed).collect()
}

#[test]
fn capitals_begin_some_words_of_the_last_two_steps_only() {
    let mark = mark(true, None);
    let b = spot(PracticeKindEnum::Letters, "b");
    let (mut large, mut all) = (0, 0);
    for seed in 0..SEEDS {
        let [keys, combinations, words, mixed] = lines_of_a_lesson(&WORDS, Some(&mark), &b, seed);
        let early = keys.concat() + &combinations.concat();
        assert_eq!(early, early.to_lowercase());
        for word in words.iter().chain(&mixed) {
            let rest: String = word.chars().skip(1).collect();
            assert_eq!(rest, rest.to_lowercase());
            large += usize::from(word.starts_with(char::is_uppercase));
            all += 1;
        }
    }
    assert!((all / 5..all / 2).contains(&large), "{large} of {all}");
}

#[test]
fn the_words_of_a_mix_of_a_row_hold_its_letters_only() {
    let list = ["ask", "flash", "had", "their", "shake", "jam", "time"];

    for line in of_a_mix(&list, "home-row", PracticeKindEnum::Letters, "k") {
        assert!(is_of(&line.concat(), "asdfghjkl"), "{line:?}");
        assert!(every(&line, 2, |word| word.contains('k')));
    }
}

#[test]
fn a_letter_without_a_word_of_its_row_takes_one_of_few_other_letters() {
    let list = ["ask", "flash", "jam"];

    for line in of_a_mix(&list, "home-row", PracticeKindEnum::Letters, "j") {
        assert!(every(&line, 2, |word| word == "jam"), "{line:?}");
    }
}

#[test]
fn an_item_without_a_word_in_its_part_takes_the_whole_list() {
    let list = ["tea", "improbable", "possibly"];

    for line in of_a_mix(&list, "long", PracticeKindEnum::Words, "tea") {
        assert!(every(&line, 3, |word| word == "tea"), "{line:?}");
        assert!(line.len() > 1);
    }
}

#[test]
fn every_word_of_a_mix_of_long_words_is_long() {
    for line in of_a_mix(&WORDS, "long", PracticeKindEnum::Words, "possibly") {
        assert!(line.iter().all(|word| word.len() >= 8), "{line:?}");
        assert!(every(&line, 3, |word| word == "possibly"));
    }
}
