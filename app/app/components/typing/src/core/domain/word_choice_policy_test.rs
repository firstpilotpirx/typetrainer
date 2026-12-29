use std::collections::BTreeSet;

use super::WordChoicePolicy;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::recent_words_value_object::RecentWordsValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

fn names(numbers: std::ops::Range<usize>) -> Vec<String> {
    numbers.map(|number| format!("word{number}")).collect()
}

fn choose(size: usize, recent: usize, count: usize, seed: u64) -> Vec<String> {
    let all = names(0..size);
    let list = WordListValueObject::from_entries(all.iter().map(String::as_str)).unwrap();
    let typed = TestWordsValueObject::new(names(0..recent));
    let mut recent = RecentWordsValueObject::default();
    recent.add(typed);
    let mut order = RandomOrderDomainService::new(seed);
    WordChoicePolicy::choose(&list, &recent, count, &mut order)
        .words()
        .to_vec()
}

fn different(words: &[String]) -> BTreeSet<&String> {
    words.iter().collect()
}

#[test]
fn a_test_holds_different_random_words() {
    let words = choose(100, 0, 20, 1);

    assert_eq!(words.len(), 20);
    assert_eq!(different(&words).len(), 20);
    assert_ne!(words, choose(100, 0, 20, 2));
}

#[test]
fn recent_words_are_avoided_while_others_are_left() {
    let words = choose(30, 10, 20, 1);

    assert_eq!(different(&words), different(&names(10..30)));
}

#[test]
fn every_other_word_is_used_before_a_recent_one() {
    let words = choose(30, 10, 25, 1);

    assert_eq!(different(&words[..20]), different(&names(10..30)));
    assert_eq!(different(&words).len(), 25);
}

#[test]
fn a_list_shorter_than_the_test_is_used_whole_before_a_word_comes_again() {
    let words = choose(10, 4, 25, 1);

    assert_eq!(words.len(), 25);
    assert_eq!(different(&words[..10]), different(&names(0..10)));
    assert_eq!(different(&words[10..20]), different(&names(0..10)));
}
