use super::{PracticeKindEnum, WeakSpotTotalsValueObject, WordListValueObject};
use crate::core::domain::weakspot::spot_list_state_enum::SpotListStateEnum;
use crate::lib_test::{catalogue, presses, spot_names as names, start_of_text};

const WORDS: [&str; 6] = ["the", "their", "about", "strength", "tho", "thy"];
const DAY: &str = "2026-01-31";

/// Texts of single letters or words and what was typed for them.
#[derive(Default)]
struct Typed {
    text: String,
    typed: String,
}

impl Typed {
    /// The word so many times right and so many times typed as the other text.
    fn and(mut self, word: &str, right: usize, other: &str, wrong: usize) -> Self {
        self.text += &format!("{word} ").repeat(right + wrong);
        self.typed += &format!("{word} ").repeat(right);
        self.typed += &format!("{other} ").repeat(wrong);
        self
    }

    fn on(&self, totals: &mut WeakSpotTotalsValueObject, day: &str, gap_ms: u32) {
        let text = self.text.trim_end();
        totals.add(
            &start_of_text(day, text),
            &presses(text, self.typed.trim_end(), gap_ms),
        );
    }
}

fn totals() -> WeakSpotTotalsValueObject {
    WeakSpotTotalsValueObject::new(&WordListValueObject::from_entries(WORDS).unwrap())
}

/// The totals after one test.
fn after(typed: &Typed) -> WeakSpotTotalsValueObject {
    let mut totals = totals();
    typed.on(&mut totals, DAY, 1);
    totals
}

fn pairs(report: &super::WeakSpotReportValueObject) -> Vec<(char, char, u32)> {
    let pairs = report.mixed_up.iter();
    pairs
        .map(|pair| (pair.expected, pair.typed, pair.times))
        .collect()
}

#[test]
fn known_weak_spots() {
    let typed = "acdefghijklmnopqstuvwxyz"
        .chars()
        .fold(Typed::default(), |typed, letter| {
            typed.and(&letter.to_string(), 99, "é", 1)
        });
    let typed = typed.and("b", 90, "é", 10).and("r", 80, "é", 20);

    let letters = after(&typed).report().letters;

    assert_eq!(names(&letters), ["r", "b"]);
    let spots = letters.spots();
    assert_eq!((spots[0].right(), spots[1].right()), (80_000, 90_000));
}

#[test]
fn new_mistakes_in_a_well_known_letter() {
    let mut totals = totals();
    Typed::default()
        .and("n", 990, "x", 10)
        .on(&mut totals, "2026-01-01", 1);
    for day in ["2026-01-02", "2026-01-03", "2026-01-04"] {
        Typed::default().and("n", 2, "x", 2).on(&mut totals, day, 1);
    }

    let letters = totals.report().letters;

    assert_eq!(names(&letters), ["n"]);
    assert_eq!(letters.spots()[0].right(), 50_000);
}

#[test]
fn slow_letter() {
    let mut totals = totals();
    Typed::default()
        .and("ab", 10, "", 0)
        .and("ac", 10, "", 0)
        .and("ad", 10, "", 0)
        .and("e", 9, "x", 1)
        .on(&mut totals, DAY, 100);
    Typed::default()
        .and("ap", 10, "", 0)
        .on(&mut totals, DAY, 300);

    let letters = totals.report().letters;

    assert_eq!(names(&letters), ["e", "p"]);
    assert_eq!(letters.spots()[1].delay_ms(), Some(300));
}

#[test]
fn learned_letter() {
    let mut totals = totals();
    Typed::default()
        .and("r", 10, "x", 10)
        .and("b", 12, "x", 8)
        .and("c", 14, "x", 6)
        .and("d", 16, "x", 4)
        .on(&mut totals, "2026-01-01", 1);
    assert_eq!(names(&totals.report().letters), ["r", "b", "c"]);

    for day in ["2026-01-02", "2026-01-03", "2026-01-04"] {
        Typed::default().and("r", 20, "", 0).on(&mut totals, day, 1);
    }

    assert_eq!(names(&totals.report().letters), ["b", "c", "d"]);
}

#[test]
fn overlapping_combinations() {
    let typed = Typed::default()
        .and("the", 8, "txe", 2)
        .and("tho", 0, "txo", 4)
        .and("thy", 0, "txy", 4);

    let combinations = after(&typed).report().combinations;

    assert_eq!(names(&combinations), ["th", "he"]);
}

#[test]
fn mixed_up_pair() {
    let typed = Typed::default()
        .and("r", 0, "s", 4)
        .and("e", 0, "i", 6)
        .and("a", 0, "q", 1);

    let report = after(&typed).report();

    assert_eq!(pairs(&report), [('e', 'i', 6), ('r', 's', 4)]);
}

#[test]
fn too_few_samples_and_no_weak_spot() {
    let report = after(&Typed::default().and("r", 10, "", 0).and("7", 3, "x", 1)).report();

    let states = [report.letters, report.words, report.symbols].map(|list| list.state());
    assert_eq!(
        states,
        [
            SpotListStateEnum::NoSpot,
            SpotListStateEnum::TooFew,
            SpotListStateEnum::TooFew,
        ]
    );
}

#[test]
fn only_this_test() {
    let totals = after(&Typed::default().and("b", 0, "x", 20));
    let text = "Their about";

    let report = totals.report_of(
        &start_of_text(DAY, text),
        &presses(text, "Rheir about", 100),
    );

    assert_eq!(names(&report.letters), ["t"]);
    assert_eq!(names(&report.words), ["their"]);
    assert_eq!(names(&report.combinations), ["th"]);
    assert_eq!(report.symbols.state(), SpotListStateEnum::NoSpot);
    assert_eq!(pairs(&report), [('T', 'R', 1)]);
}

#[test]
fn a_letter_without_a_word_is_no_mistake_to_practise() {
    let catalogue = catalogue(&WORDS);
    let totals = after(&Typed::default().and("q", 5, "x", 5).and("r", 9, "x", 1));

    let mistakes = totals.mistakes(&catalogue.groups()[0]);

    assert_eq!(names(&mistakes), ["r"]);
    assert_eq!(names(&totals.report().letters), ["q", "r"]);
}

#[test]
fn mistakes_of_a_group() {
    let catalogue = catalogue(&WORDS);
    let totals = after(
        &Typed::default()
            .and("about", 5, "abxut", 5)
            .and("r", 15, "x", 5)
            .and("7", 9, "x", 1),
    );
    let mistakes = |kind, id| {
        let mut groups = catalogue.groups().iter();
        totals.mistakes(groups.find(|group| group.is(kind, id)).unwrap())
    };
    let named = |kind, id| {
        let spots = mistakes(kind, id).spots().to_vec();
        spots
            .iter()
            .map(|spot| spot.name().to_owned())
            .collect::<Vec<_>>()
    };

    assert_eq!(named(PracticeKindEnum::Letters, "all"), ["o", "r"]);
    assert_eq!(named(PracticeKindEnum::Letters, "left-hand"), ["r"]);
    assert_eq!(named(PracticeKindEnum::Combinations, "5"), ["about"]);
    assert_eq!(named(PracticeKindEnum::Words, "medium"), ["about"]);
    assert_eq!(named(PracticeKindEnum::Numbers, "right-hand"), ["7"]);
    assert_eq!(
        mistakes(PracticeKindEnum::Words, "short").state(),
        SpotListStateEnum::TooFew
    );
    assert_eq!(
        mistakes(PracticeKindEnum::Letters, "home-row").state(),
        SpotListStateEnum::NoSpot
    );
}

#[test]
fn mixed_up_letters_count_both_ways_the_most_frequent_first() {
    let mut totals = totals();
    Typed::default()
        .and("b", 1, "n", 2)
        .and("n", 1, "b", 1)
        .and("b", 1, "v", 1)
        .and("e", 1, "b", 1)
        .on(&mut totals, DAY, 1);

    assert_eq!(totals.mixed_up_with('b'), ['n', 'e', 'v']);
    assert_eq!(totals.mixed_up_with('q'), []);
}

#[test]
fn one_spot_weak_by_mistakes() {
    let history = crate::lib_test::with_a_weak_r();
    let is_weak = |name| {
        let key = crate::lib_test::spot(PracticeKindEnum::Letters, name);
        history.spots().is_mistyped(&key)
    };

    assert_eq!(["r", "b"].map(is_weak), [true, false]);
}
