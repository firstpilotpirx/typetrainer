//! Two letters the user mixes up.

use std::cmp::Reverse;
use std::collections::HashMap;

/// How many pairs are shown.
const SHOWN: usize = 4;

/// A letter of the text, what was typed for it and how many times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MixedUpPairValueObject {
    pub(crate) expected: char,
    pub(crate) typed: char,
    pub(crate) times: u32,
}

impl MixedUpPairValueObject {
    /// The most frequent pairs that came at least so many times.
    pub(crate) fn most_frequent(pairs: &HashMap<(char, char), u32>, fewest: u32) -> Vec<Self> {
        let mut frequent: Vec<Self> = pairs
            .iter()
            .filter(|&(_, &times)| times >= fewest)
            .map(|(&(expected, typed), &times)| Self {
                expected,
                typed,
                times,
            })
            .collect();
        frequent.sort_by_key(|pair| (Reverse(pair.times), pair.expected, pair.typed));
        frequent.truncate(SHOWN);
        frequent
    }
}

#[cfg(test)]
#[path = "mixed_up_pair_value_object_test.rs"]
mod mixed_up_pair_value_object_test;
