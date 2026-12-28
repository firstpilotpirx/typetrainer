//! Which words a new test gets.

use super::random_order_domain_service::RandomOrderDomainService;
use super::recent_words_value_object::RecentWordsValueObject;
use super::test_words_value_object::TestWordsValueObject;
use super::word_list_value_object::WordListValueObject;

/// Chooses random words and avoids the recent ones while others are left.
#[derive(Debug)]
pub(crate) struct WordChoicePolicy;

impl WordChoicePolicy {
    /// The words of a new test. A list too short for that leads to recent words, and one
    /// shorter than the test to the whole list again.
    pub(crate) fn choose(
        list: &WordListValueObject,
        recent: &RecentWordsValueObject,
        count: usize,
        order: &mut RandomOrderDomainService,
    ) -> TestWordsValueObject {
        let (mut again, mut chosen): (Vec<String>, Vec<String>) = list
            .words()
            .iter()
            .cloned()
            .partition(|word| recent.contains(word));
        order.shuffle(&mut chosen);
        order.shuffle(&mut again);
        chosen.append(&mut again);
        while chosen.len() < count {
            let mut round = list.words().to_vec();
            order.shuffle(&mut round);
            chosen.append(&mut round);
        }
        chosen.truncate(count);
        TestWordsValueObject::new(chosen)
    }
}

#[cfg(test)]
#[path = "word_choice_policy_test.rs"]
mod word_choice_policy_test;
