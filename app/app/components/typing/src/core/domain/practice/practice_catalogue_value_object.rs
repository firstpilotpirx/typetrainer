//! Everything the user can train with one word list.

use std::collections::BTreeSet;

use super::frequent_combinations_domain_service::{
    COMBINATION_SIZES, FrequentCombinationsDomainService,
};
use super::practice_choice_value_object::PracticeChoiceValueObject;
use super::practice_error::PracticeError;
use super::practice_group_value_object::PracticeGroupValueObject;
use super::practice_kind_enum::PracticeKindEnum;
use super::practice_word_rule_enum::PracticeWordRuleEnum;
use crate::core::domain::word_frequencies_value_object::WordFrequenciesValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// The name of a group, its items one by one, and the rule for its words.
type GroupRow = (&'static str, &'static str, PracticeWordRuleEnum);

/// The group that holds everything of its kind.
const EVERY: &str = "all";

const LETTERS: [GroupRow; 6] = [
    (
        EVERY,
        "qwertyuiopasdfghjklzxcvbnm",
        PracticeWordRuleEnum::Holding,
    ),
    ("top-row", "qwertyuiop", PracticeWordRuleEnum::MadeOf),
    ("home-row", "asdfghjkl", PracticeWordRuleEnum::MadeOf),
    ("bottom-row", "zxcvbnm", PracticeWordRuleEnum::MadeOf),
    ("left-hand", "qwertasdfgzxcvb", PracticeWordRuleEnum::MadeOf),
    ("right-hand", "yuiophjklnm", PracticeWordRuleEnum::MadeOf),
];
const WORDS: [GroupRow; 4] = [
    (EVERY, "", PracticeWordRuleEnum::Every),
    ("short", "", PracticeWordRuleEnum::OfLength(1, 4)),
    ("medium", "", PracticeWordRuleEnum::OfLength(5, 7)),
    ("long", "", PracticeWordRuleEnum::OfLength(8, usize::MAX)),
];
const NUMBERS: [GroupRow; 3] = [
    (EVERY, "1234567890", PracticeWordRuleEnum::Every),
    ("left-hand", "12345", PracticeWordRuleEnum::Every),
    ("right-hand", "67890", PracticeWordRuleEnum::Every),
];
const SYMBOLS: [GroupRow; 4] = [
    (
        EVERY,
        ".,;:!?'\"-()[]{}<>@#$%&*_+=/\\|~^`",
        PracticeWordRuleEnum::Every,
    ),
    ("punctuation", ".,;:!?'\"-", PracticeWordRuleEnum::Every),
    ("brackets", "()[]{}<>", PracticeWordRuleEnum::Every),
    ("signs", "@#$%&*_+=/\\|~^`", PracticeWordRuleEnum::Every),
];

/// The groups of every kind and the words of the list in small letters with their frequencies.
#[derive(Debug)]
pub(crate) struct PracticeCatalogueValueObject {
    words: Vec<String>,
    frequencies: WordFrequenciesValueObject,
    groups: Vec<PracticeGroupValueObject>,
}

impl PracticeCatalogueValueObject {
    pub(crate) fn from_list(list: &WordListValueObject) -> Self {
        let small: BTreeSet<String> = list
            .words()
            .iter()
            .map(|word| word.to_lowercase())
            .collect();
        let words: Vec<String> = small.into_iter().collect();
        let frequencies = list.frequencies().clone();
        let mut groups = groups_of(PracticeKindEnum::Letters, &LETTERS, &words);
        groups.extend(COMBINATION_SIZES.map(|letters| {
            PracticeGroupValueObject::new(
                PracticeKindEnum::Combinations,
                &letters.to_string(),
                FrequentCombinationsDomainService::find(&words, &frequencies, letters),
                PracticeWordRuleEnum::Holding,
                &words,
            )
        }));
        groups.extend(groups_of(PracticeKindEnum::Words, &WORDS, &words));
        groups.extend(groups_of(PracticeKindEnum::Numbers, &NUMBERS, &words));
        groups.extend(groups_of(PracticeKindEnum::Symbols, &SYMBOLS, &words));
        Self {
            words,
            frequencies,
            groups,
        }
    }

    /// The words of the list in small letters.
    pub(crate) fn words(&self) -> &[String] {
        &self.words
    }

    pub(crate) fn frequencies(&self) -> &WordFrequenciesValueObject {
        &self.frequencies
    }

    pub(crate) fn groups(&self) -> &[PracticeGroupValueObject] {
        &self.groups
    }

    /// Every letter, digit or symbol of a kind.
    pub(crate) fn signs(&self, kind: PracticeKindEnum) -> &[String] {
        self.named(kind, EVERY)
            .map_or(&[], PracticeGroupValueObject::items)
    }

    /// The group of a kind with that name.
    pub(crate) fn named(
        &self,
        kind: PracticeKindEnum,
        id: &str,
    ) -> Option<&PracticeGroupValueObject> {
        self.groups.iter().find(|group| group.is(kind, id))
    }

    /// The lists to look for a word of a group in: the closest to it first, the whole list last.
    pub(crate) fn word_lists(&self, kind: PracticeKindEnum, id: &str) -> Vec<Vec<String>> {
        let group = self.named(kind, id);
        let mut lists = group.map_or_else(Vec::new, |group| group.word_lists(&self.words));
        lists.push(self.words.clone());
        lists
    }

    /// The group a choice names.
    pub(crate) fn group(
        &self,
        choice: &PracticeChoiceValueObject,
    ) -> Result<&PracticeGroupValueObject, PracticeError> {
        self.named(choice.kind(), choice.group())
            .ok_or_else(|| PracticeError::UnknownGroup {
                group: choice.group().to_owned(),
            })
    }

    /// Every word of the list, when it has all single items of the choice; these need not be in
    /// its group.
    pub(crate) fn words_with(
        &self,
        choice: &PracticeChoiceValueObject,
    ) -> Result<&[String], PracticeError> {
        self.group(choice)?;
        for item in choice.chosen() {
            self.check(choice.kind(), item)?;
        }
        Ok(&self.words)
    }

    /// Refuses an item that is not of its kind or in none of the words.
    pub(crate) fn check(&self, kind: PracticeKindEnum, item: &str) -> Result<(), PracticeError> {
        if is_in_words(&self.words, kind, item) {
            return Ok(());
        }
        Err(PracticeError::NotInWords {
            item: item.to_owned(),
        })
    }

    /// The items a choice trains and the words of the list for them.
    pub(crate) fn find<'a>(
        &'a self,
        choice: &'a PracticeChoiceValueObject,
    ) -> Result<(&'a [String], Vec<String>), PracticeError> {
        let group = self.group(choice)?;
        let trained = group.trained(choice.chosen())?;
        Ok((trained, group.words(&self.words, trained)?))
    }
}

/// Whether the item is of the kind and, when it has letters, in one of the words.
fn is_in_words(words: &[String], kind: PracticeKindEnum, item: &str) -> bool {
    let letters = item.chars().count();
    match kind {
        PracticeKindEnum::Letters => letters == 1 && is_held(words, item),
        PracticeKindEnum::Combinations => {
            COMBINATION_SIZES.contains(&letters) && is_held(words, item)
        }
        PracticeKindEnum::Words => words.iter().any(|word| word == item),
        PracticeKindEnum::Numbers => is_one(item, |sign| sign.is_ascii_digit()),
        PracticeKindEnum::Symbols => is_one(item, |sign| sign.is_ascii_punctuation()),
    }
}

/// Whether the item is one letter or sign that fits.
fn is_one(item: &str, fits: fn(char) -> bool) -> bool {
    let mut signs = item.chars();
    signs.next().is_some_and(fits) && signs.next().is_none()
}

fn is_held(words: &[String], letters: &str) -> bool {
    letters.chars().all(char::is_alphabetic) && words.iter().any(|word| word.contains(letters))
}

fn groups_of(
    kind: PracticeKindEnum,
    rows: &[GroupRow],
    words: &[String],
) -> Vec<PracticeGroupValueObject> {
    rows.iter()
        .map(|&(id, items, rule)| {
            let items = items.chars().map(String::from).collect();
            PracticeGroupValueObject::new(kind, id, items, rule, words)
        })
        .collect()
}

#[cfg(test)]
#[path = "practice_catalogue_value_object_test.rs"]
mod practice_catalogue_value_object_test;
