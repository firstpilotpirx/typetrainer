//! Which letter combinations are frequent.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use crate::core::domain::word_frequencies_value_object::WordFrequenciesValueObject;

/// How many combinations of one size are offered.
const OFFERED: usize = 48;
/// How many combinations with a part are found: a step is one line and needs no more.
const WITH_A_PART: usize = 12;
/// How many letters a combination can have.
pub(crate) const COMBINATION_SIZES: [usize; 4] = [2, 3, 4, 5];

/// Finds the combinations that stand in text most often.
#[derive(Debug)]
pub(crate) struct FrequentCombinationsDomainService;

impl FrequentCombinationsDomainService {
    /// The most frequent combinations of so many letters, by the frequencies of all words that hold
    /// them together. Equally frequent ones stand by the alphabet.
    pub(crate) fn find(
        list: &[String],
        frequencies: &WordFrequenciesValueObject,
        letters: usize,
    ) -> Vec<String> {
        let mut ranked = Self::ranked(list, frequencies, letters, "");
        ranked.truncate(OFFERED);
        ranked
    }

    /// The most frequent ones of those that hold the part; fewer than are offered.
    pub(crate) fn holding(
        list: &[String],
        frequencies: &WordFrequenciesValueObject,
        letters: usize,
        part: &str,
    ) -> Vec<String> {
        let mut ranked = Self::ranked(list, frequencies, letters, part);
        ranked.truncate(WITH_A_PART);
        ranked
    }

    /// Every combination that holds the part, the most frequent first.
    fn ranked(
        list: &[String],
        frequencies: &WordFrequenciesValueObject,
        letters: usize,
        part: &str,
    ) -> Vec<String> {
        let mut totals: BTreeMap<&str, u64> = BTreeMap::new();
        for word in list.iter().filter(|word| word.contains(part)) {
            let frequency = frequencies.of(word);
            let held: BTreeSet<&str> = Self::in_word(word, letters)
                .filter(|combination| combination.contains(part))
                .collect();
            for combination in held {
                *totals.entry(combination).or_default() += frequency;
            }
        }
        let mut ranked: Vec<(&str, u64)> = totals.into_iter().collect();
        ranked.sort_by_key(|&(_, total)| Reverse(total));
        ranked
            .into_iter()
            .map(|(combination, _)| combination.to_owned())
            .collect()
    }

    /// The combinations of one word; one that stands in it twice comes twice.
    pub(crate) fn in_word(word: &str, letters: usize) -> impl Iterator<Item = &str> {
        word.split(|sign: char| !sign.is_alphabetic())
            .flat_map(move |run| pieces(run, letters))
    }
}

/// Every row of so many letters.
fn pieces(run: &str, letters: usize) -> Vec<&str> {
    let places = run.char_indices().map(|(at, _)| at);
    let cuts: Vec<usize> = places.chain([run.len()]).collect();
    cuts.windows(letters + 1)
        .map(|cut| &run[cut[0]..cut[letters]])
        .collect()
}

#[cfg(test)]
#[path = "frequent_combinations_domain_service_test.rs"]
mod frequent_combinations_domain_service_test;
