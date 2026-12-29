use super::TestWordsValueObject;

#[test]
fn the_words_keep_their_order() {
    let words = TestWordsValueObject::new(vec!["their".to_owned(), "about".to_owned()]);

    assert_eq!(words.words(), ["their", "about"]);
}
