use super::TestStartValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::lib_test::{ladder_line, length, practice, spot, start, start_by_steps};
use crate::{LadderStepEnum, PracticeKindEnum};

#[test]
fn starts_with_other_words_differ() {
    let start_with = |word: &str| TestStartValueObject {
        length: length(60),
        started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
        words: TestWordsValueObject::new(vec![word.to_owned()]),
        practice: None,
        steps: None,
    };

    assert_eq!(start_with("their"), start_with("their"));
    assert_ne!(start_with("their"), start_with("there"));
}

#[test]
fn a_choice_and_steps_are_both_practice() {
    let chosen = TestStartValueObject {
        practice: Some(practice(PracticeKindEnum::Words, "all", &[])),
        ..start("their")
    };

    assert!(!start("their").is_practice());
    assert!(chosen.is_practice());
    assert!(start_by_steps(&["bnbn nbnb"]).is_practice());
}

#[test]
fn only_practice_by_steps_grows() {
    let line = ladder_line(
        &spot(PracticeKindEnum::Letters, "b"),
        LadderStepEnum::Combinations,
        "ab be",
    );
    let mut growing = start_by_steps(&["bnbn nbnb"]);
    let mut test = start("their");

    growing.add_line(line.clone());
    test.add_line(line.clone());

    assert_eq!(growing.words.words(), ["bnbn", "nbnb", "ab", "be"]);
    assert_eq!(growing.steps.unwrap().lines.last(), Some(&line));
    assert_eq!(test, start("their"));
}
