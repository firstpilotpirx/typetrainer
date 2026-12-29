use super::WordListValueObject;

#[test]
fn every_word_is_kept_once_without_the_spaces_around_it() {
    let list = WordListValueObject::from_entries([" their", "about\r", "", "their"]).unwrap();

    assert_eq!(list.words(), ["about", "their"]);
}

#[test]
fn an_entry_with_a_space_inside_is_no_word() {
    let list = WordListValueObject::from_entries(["two words", "one"]).unwrap();

    assert_eq!(list.words(), ["one"]);
}

#[test]
fn a_list_without_a_word_is_no_list() {
    assert_eq!(WordListValueObject::from_entries(["", "  "]), None);
}
