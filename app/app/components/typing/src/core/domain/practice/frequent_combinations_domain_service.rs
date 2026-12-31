//! Which letter combinations are frequent.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// How many combinations of one size are offered.
const OFFERED: usize = 12;
/// How many letters a combination can have.
pub(crate) const COMBINATION_SIZES: [usize; 4] = [2, 3, 4, 5];

/// Finds the combinations most words hold.
#[derive(Debug)]
pub(crate) struct FrequentCombinationsDomainService;

impl FrequentCombinationsDomainService {
    /// The most frequent combinations of so many letters, by the number of words that hold them.
    /// Equally frequent ones stand by the alphabet.
    pub(crate) fn find(list: &[String], letters: usize) -> Vec<String> {
        Self::holding(list, letters, "")
    }

    /// The same of those that hold the part.
    pub(crate) fn holding(list: &[String], letters: usize, part: &str) -> Vec<String> {
        let mut holders: BTreeMap<String, usize> = BTreeMap::new();
        for word in list.iter().filter(|word| word.contains(part)) {
            let mut held = Self::in_word(word, letters);
            held.retain(|combination| combination.contains(part));
            for combination in held {
                *holders.entry(combination).or_default() += 1;
            }
        }
        let mut ranked: Vec<(String, usize)> = holders.into_iter().collect();
        ranked.sort_by_key(|&(_, words)| Reverse(words));
        ranked
            .into_iter()
            .take(OFFERED)
            .map(|(combination, _)| combination)
            .collect()
    }

    /// The different combinations of one word.
    pub(crate) fn in_word(word: &str, letters: usize) -> BTreeSet<String> {
        let held: Vec<char> = word.chars().collect();
        held.windows(letters)
            .filter(|part| is_of_letters(part))
            .map(|part| part.iter().collect())
            .collect()
    }
}

fn is_of_letters(part: &[char]) -> bool {
    part.iter().all(|letter| letter.is_alphabetic())
}

#[cfg(test)]
#[path = "frequent_combinations_domain_service_test.rs"]
mod frequent_combinations_domain_service_test;
