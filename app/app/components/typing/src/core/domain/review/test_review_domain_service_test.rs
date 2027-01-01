use super::{KeyEventValueObject, TestReviewDomainService, TestReviewValueObject};
use crate::core::domain::review::mistake_value_object::MistakeValueObject;
use crate::core::domain::review::place_mark_enum::PlaceMarkEnum;
use crate::lib_test::{WHOLE, presses, start_of_text};

const GAP_MS: u32 = 100;

fn review_keys(text: &str, keys: &[KeyEventValueObject]) -> TestReviewValueObject {
    TestReviewDomainService::count(&start_of_text("2026-01-31", text), WHOLE, keys)
}

fn review(text: &str, typed: &str) -> TestReviewValueObject {
    review_keys(text, &presses(text, typed, GAP_MS))
}

fn mistake(
    (word, at): (&str, u32),
    (needed, typed): (&str, &str),
    erased: u32,
    corrected: bool,
) -> MistakeValueObject {
    MistakeValueObject {
        word: word.to_owned(),
        at,
        needed: needed.to_owned(),
        typed: typed.to_owned(),
        erased,
        corrected,
    }
}

fn runs(review: &TestReviewValueObject) -> Vec<(&str, PlaceMarkEnum)> {
    let runs = review.text.iter();
    runs.map(|run| (run.letters.as_str(), run.mark)).collect()
}

#[test]
fn three_kinds_of_places() {
    let review = review("the house", "tx⌫he hoise");

    assert_eq!(
        runs(&review),
        [
            ("t", PlaceMarkEnum::Right),
            ("h", PlaceMarkEnum::Corrected),
            ("e ho", PlaceMarkEnum::Right),
            ("u", PlaceMarkEnum::Wrong),
            ("se", PlaceMarkEnum::Right),
        ]
    );
}

#[test]
fn corrected_mistake() {
    let review = review("through", "thrp⌫ough");

    let expected = mistake(("through", 3), ("o", "p"), 1, true);
    assert_eq!(review.mistakes, [expected]);
}

#[test]
fn right_letters_erased_too() {
    let review = review("through", "thrpug⌫⌫⌫ough");

    let expected = mistake(("through", 3), ("o", "p"), 3, true);
    assert_eq!(review.mistakes, [expected]);
}

#[test]
fn skipped_letter() {
    let review = review("through it", "though it");

    let expected = mistake(("through", 2), ("rough", "ough "), 0, false);
    assert_eq!(review.mistakes, [expected]);
}

#[test]
fn erased_and_not_typed_again() {
    let review = review("through", "thrp⌫");

    let expected = mistake(("through", 3), ("o", "p"), 1, false);
    assert_eq!(review.mistakes, [expected]);
    assert_eq!(runs(&review), [("thr", PlaceMarkEnum::Right)]);
}

#[test]
fn numbers_of_one_test() {
    let review = review("abcde fghij", "x⌫ay⌫bxd⌫⌫cde xgh⌫⌫⌫fghxj");

    let numbers = review.corrections;
    assert_eq!((numbers.mistakes, numbers.corrected), (5, 4));
    assert_eq!((numbers.left(), numbers.erased), (1, 7));
    assert_eq!(numbers.counted_ms, 60_000);
}

#[test]
fn right_letters_erased_without_a_mistake() {
    let review = review("the", "the⌫⌫he");

    assert_eq!(review.mistakes, []);
    assert_eq!(
        (review.corrections.mistakes, review.corrections.erased),
        (0, 2)
    );
    assert_eq!(review.corrections.time_ms, 0);
}

#[test]
fn pause_during_a_correction() {
    let mut keys = presses("a", "x⌫a", GAP_MS);
    keys[1].at_ms = 10_000;
    keys[2].at_ms = 11_000;

    assert_eq!(review_keys("a", &keys).corrections.time_ms, 1_000);
}

#[test]
fn two_open_mistakes_count_a_pause_once() {
    let review = review("abc", "xbz⌫⌫⌫abc");

    let first = mistake(("abc", 0), ("a", "x"), 2, true);
    let second = mistake(("abc", 2), ("c", "z"), 1, true);
    assert_eq!(review.mistakes, [first, second]);
    assert_eq!(review.corrections.time_ms, 8 * u64::from(GAP_MS));
}

#[test]
fn a_mistake_retyped_wrong_is_left_wrong_and_takes_no_time() {
    let review = review("ab", "x⌫yb");

    let first = mistake(("ab", 0), ("a", "x"), 1, false);
    let second = mistake(("ab", 0), ("a", "y"), 0, false);
    assert_eq!(review.mistakes, [first, second]);
    assert_eq!(review.corrections.time_ms, 0);
}

#[test]
fn a_mistake_at_the_end_of_a_line_shows_the_sign_of_enter() {
    let mut keys = presses("one two", "onextwo", GAP_MS);
    keys[3].expected = '↵';

    let review = review_keys("one two", &keys);

    let expected = mistake(("one", 3), ("↵", "x"), 0, false);
    assert_eq!(review.mistakes, [expected]);
    assert_eq!(runs(&review)[1], ("↵", PlaceMarkEnum::Wrong));
}

#[test]
fn presses_after_the_end_do_not_count() {
    let mut keys = presses("abc", "abx", GAP_MS);
    keys[2].at_ms = 60_000;

    let review = review_keys("abc", &keys);

    assert_eq!(runs(&review), [("ab", PlaceMarkEnum::Right)]);
    assert_eq!(review.mistakes, []);
}
