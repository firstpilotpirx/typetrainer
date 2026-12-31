use super::TestWordsValueObject;

#[test]
fn the_words_keep_their_order() {
    let mut words = TestWordsValueObject::new(vec!["their".to_owned(), "about".to_owned()]);

    words.extend(&["way".to_owned()]);

    assert_eq!(words.words(), ["their", "about", "way"]);
}
