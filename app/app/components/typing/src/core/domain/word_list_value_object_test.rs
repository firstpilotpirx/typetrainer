use super::WordListValueObject;

#[test]
fn every_word_is_kept_once_without_the_spaces_around_it() {
    let list = WordListValueObject::from_entries([" their", "about\r", "", "their"]).unwrap();

    assert_eq!(list.words(), ["about", "their"]);
}

#[test]
fn an_entry_with_a_space_or_a_tab_inside_is_no_word() {
    let list = WordListValueObject::from_entries(["two words", "the\t500", "one"]).unwrap();

    assert_eq!(list.words(), ["one"]);
}

#[test]
fn a_list_without_a_word_is_no_list() {
    assert_eq!(WordListValueObject::from_entries(["", "  "]), None);
}

#[test]
fn a_word_keeps_the_frequency_it_came_with() {
    let list = WordListValueObject::from_frequencies([("the ", 500), ("torque", 4)]).unwrap();

    assert_eq!(list.words(), ["the", "torque"]);
    assert_eq!(list.frequencies().of("the"), 500);
    assert_eq!(list.frequencies().of("torque"), 4);
}

#[test]
fn a_word_without_a_frequency_counts_one() {
    let list = WordListValueObject::from_entries(["the", "The", "the"]).unwrap();

    assert_eq!(list.words(), ["The", "the"]);
    assert_eq!(list.frequencies().of("the"), 1);
}

#[test]
fn both_spellings_of_a_word_share_the_highest_frequency() {
    let list = WordListValueObject::from_frequencies([("us", 9), ("US", 7)]).unwrap();

    assert_eq!(list.words(), ["US", "us"]);
    assert_eq!(list.frequencies().of("us"), 9);
}
