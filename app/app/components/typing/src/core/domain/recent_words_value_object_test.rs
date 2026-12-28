use super::RecentWordsValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

fn typed(names: impl IntoIterator<Item = usize>) -> Vec<TestWordsValueObject> {
    names
        .into_iter()
        .map(|name| TestWordsValueObject::new(vec![format!("word{name}")]))
        .collect()
}

#[test]
fn the_words_of_the_last_ten_tests_are_recent() {
    let recent = RecentWordsValueObject::of(typed(1..=11));

    assert!(!recent.contains("word1"));
    assert!((2..=11).all(|name| recent.contains(&format!("word{name}"))));
}

#[test]
fn with_fewer_tests_all_their_words_are_recent() {
    let recent = RecentWordsValueObject::of(typed([1, 2]));

    assert!(recent.contains("word1") && recent.contains("word2"));
    assert!(!RecentWordsValueObject::default().contains("word1"));
}
