use std::ops::Range;

use super::{PracticeKindEnum, SpotStretchDomainService, VocabularyValueObject};
use crate::core::domain::word_list_value_object::WordListValueObject;

fn found(word: &str, kind: PracticeKindEnum) -> Vec<(String, Range<usize>)> {
    let list = WordListValueObject::from_entries(["the", "one", "two", "don't"]).unwrap();
    let stretches = SpotStretchDomainService::find(word, &VocabularyValueObject::from_list(&list));
    stretches
        .into_iter()
        .filter(|(key, _)| key.kind == kind)
        .map(|(key, places)| (key.name, places))
        .collect()
}

fn names(word: &str, kind: PracticeKindEnum) -> Vec<String> {
    found(word, kind)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn a_capital_counts_as_its_small_letter() {
    assert_eq!(names("The", PracticeKindEnum::Letters), ["t", "h", "e"]);
    assert_eq!(
        names("The", PracticeKindEnum::Combinations),
        ["th", "he", "the"]
    );
    assert_eq!(
        found("The", PracticeKindEnum::Words),
        [("the".to_owned(), 0..3)]
    );
}

#[test]
fn a_group_of_the_warm_up_is_no_word_and_no_combination() {
    assert_eq!(names("rbrb", PracticeKindEnum::Words).len(), 0);
    assert_eq!(names("rbrb", PracticeKindEnum::Combinations).len(), 0);
    assert_eq!(names("rbrb", PracticeKindEnum::Letters).len(), 4);
}

#[test]
fn words_beside_symbols_and_digits() {
    assert_eq!(
        found("one=two", PracticeKindEnum::Words),
        [("one".to_owned(), 0..3), ("two".to_owned(), 4..7)]
    );
    assert_eq!(names("one=two", PracticeKindEnum::Symbols), ["="]);
    assert_eq!(names("#12", PracticeKindEnum::Numbers), ["1", "2"]);
    assert_eq!(names("don't", PracticeKindEnum::Words), ["don't"]);
}
