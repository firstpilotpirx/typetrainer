//! Which letters, combinations and words can be practised.

use std::collections::HashSet;
use std::sync::Arc;

use crate::core::domain::practice::frequent_combinations_domain_service::{
    COMBINATION_SIZES, FrequentCombinationsDomainService,
};
use crate::core::domain::word_list_value_object::WordListValueObject;

/// The words of the word list and the combinations inside them, in small letters; a copy shares
/// them.
#[derive(Debug, Clone, Default)]
pub(crate) struct VocabularyValueObject {
    words: Arc<HashSet<String>>,
    combinations: Arc<HashSet<String>>,
}

impl VocabularyValueObject {
    pub(crate) fn from_list(list: &WordListValueObject) -> Self {
        let words: HashSet<String> = list
            .words()
            .iter()
            .map(|word| word.to_lowercase())
            .collect();
        let combinations: HashSet<&str> = words
            .iter()
            .flat_map(|word| {
                COMBINATION_SIZES
                    .into_iter()
                    .flat_map(|size| FrequentCombinationsDomainService::in_word(word, size))
            })
            .collect();
        let combinations = combinations.into_iter().map(str::to_owned).collect();
        Self {
            combinations: Arc::new(combinations),
            words: Arc::new(words),
        }
    }

    pub(crate) fn has_word(&self, word: &str) -> bool {
        self.words.contains(word)
    }

    pub(crate) fn has_letter(&self, letter: &str) -> bool {
        self.words.iter().any(|word| word.contains(letter))
    }

    pub(crate) fn has_combination(&self, combination: &str) -> bool {
        self.combinations.contains(combination)
    }
}

#[cfg(test)]
#[path = "vocabulary_value_object_test.rs"]
mod vocabulary_value_object_test;
