use super::{VocabularyValueObject, WordListValueObject};

#[test]
fn letters_words_and_combinations_are_known_in_small_letters() {
    let list = WordListValueObject::from_entries(["Don't", "their"]).unwrap();

    let vocabulary = VocabularyValueObject::from_list(&list);

    assert!(vocabulary.has_word("don't") && !vocabulary.has_word("the"));
    assert!(vocabulary.has_letter("d") && !vocabulary.has_letter("q"));
    assert!(vocabulary.has_combination("do") && vocabulary.has_combination("their"));
    assert!(!vocabulary.has_combination("n't") && !vocabulary.has_combination("rb"));
}
