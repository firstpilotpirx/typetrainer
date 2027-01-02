//! Which spot is meant.

use std::cmp::Ordering;

use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

const FEWEST_OF_A_LETTER: u32 = 10;
const FEWEST_OF_A_COMBINATION: u32 = 5;
const FEWEST_OF_A_DIGIT_OR_SYMBOL: u32 = 5;
const FEWEST_OF_A_WORD: u32 = 2;

/// A letter, combination, word, digit or symbol in small letters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SpotKeyValueObject {
    pub kind: PracticeKindEnum,
    pub name: String,
}

impl SpotKeyValueObject {
    #[must_use]
    pub fn new(kind: PracticeKindEnum, name: String) -> Self {
        Self { kind, name }
    }

    pub(crate) fn is_letter(&self) -> bool {
        self.kind == PracticeKindEnum::Letters
    }

    /// How many samples it takes to judge the spot.
    pub(crate) fn fewest_samples(&self) -> u32 {
        match self.kind {
            PracticeKindEnum::Letters => FEWEST_OF_A_LETTER,
            PracticeKindEnum::Combinations => FEWEST_OF_A_COMBINATION,
            PracticeKindEnum::Words => FEWEST_OF_A_WORD,
            PracticeKindEnum::Numbers | PracticeKindEnum::Symbols => FEWEST_OF_A_DIGIT_OR_SYMBOL,
        }
    }

    /// The order of equally weak spots: the shorter first, then the alphabet.
    pub(crate) fn order(&self, other: &Self) -> Ordering {
        let length = |key: &Self| key.name.chars().count();
        length(self)
            .cmp(&length(other))
            .then_with(|| self.name.cmp(&other.name))
    }
}

#[cfg(test)]
#[path = "spot_key_value_object_test.rs"]
mod spot_key_value_object_test;
