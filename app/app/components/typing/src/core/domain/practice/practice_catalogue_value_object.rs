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
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::word_frequencies_value_object::WordFrequenciesValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// The name of a group, its items one by one, and the rule for its words.
type GroupRow<'a> = (&'static str, &'a str, PracticeWordRuleEnum);

/// The group that holds everything of its kind.
const EVERY: &str = "all";

const WORDS: [GroupRow<'static>; 4] = [
    (EVERY, "", PracticeWordRuleEnum::Every),
    ("short", "", PracticeWordRuleEnum::OfLength(1, 4)),
    ("medium", "", PracticeWordRuleEnum::OfLength(5, 7)),
    ("long", "", PracticeWordRuleEnum::OfLength(8, usize::MAX)),
];
const NUMBERS: [GroupRow<'static>; 3] = [
    (EVERY, "1234567890", PracticeWordRuleEnum::Every),
    ("left-hand", "12345", PracticeWordRuleEnum::Every),
    ("right-hand", "67890", PracticeWordRuleEnum::Every),
];
const SYMBOLS: [GroupRow<'static>; 4] = [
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
    /// The groups of every kind, those of letters for the normal layout.
    groups: Vec<PracticeGroupValueObject>,
    /// The groups of letters for each other layout.
    other_letters: Vec<(LayoutEnum, Vec<PracticeGroupValueObject>)>,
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
        let mut groups = letters_of(LayoutEnum::default(), &words);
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
            other_letters: other_letters_of(&words),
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

    /// The groups of every kind in the order to show, those of letters for the normal layout.
    pub(crate) fn groups(&self) -> &[PracticeGroupValueObject] {
        &self.groups
    }

    /// Every letter, digit or symbol of a kind.
    pub(crate) fn signs(&self, kind: PracticeKindEnum) -> &[String] {
        self.named(kind, EVERY, LayoutEnum::default())
            .map_or(&[], PracticeGroupValueObject::items)
    }

    /// The group of a kind with that name; the layout matters for letters only.
    pub(crate) fn named(
        &self,
        kind: PracticeKindEnum,
        id: &str,
        layout: LayoutEnum,
    ) -> Option<&PracticeGroupValueObject> {
        let mut groups = self.groups_in(layout);
        groups.find(|group| group.is(kind, id))
    }

    /// The groups of every kind, those of letters for the layout first.
    fn groups_in(&self, layout: LayoutEnum) -> impl Iterator<Item = &PracticeGroupValueObject> {
        let others = self.other_letters.iter();
        let of_layout = others.filter(move |&&(other, _)| other == layout);
        of_layout.flat_map(|(_, groups)| groups).chain(&self.groups)
    }

    /// The lists to look for a word of a group in: the closest to it first, the whole list last.
    pub(crate) fn word_lists(
        &self,
        kind: PracticeKindEnum,
        id: &str,
        layout: LayoutEnum,
    ) -> Vec<Vec<String>> {
        let group = self.named(kind, id, layout);
        let mut lists = group.map_or_else(Vec::new, |group| group.word_lists(&self.words));
        lists.push(self.words.clone());
        lists
    }

    /// The group a choice names, of letters for the normal layout.
    pub(crate) fn group(
        &self,
        choice: &PracticeChoiceValueObject,
    ) -> Result<&PracticeGroupValueObject, PracticeError> {
        self.named(choice.kind(), choice.group(), LayoutEnum::default())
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

/// The groups of letters for every layout but the normal one.
fn other_letters_of(words: &[String]) -> Vec<(LayoutEnum, Vec<PracticeGroupValueObject>)> {
    let others = LayoutEnum::ALL.into_iter();
    others
        .filter(|&layout| layout != LayoutEnum::default())
        .map(|layout| (layout, letters_of(layout, words)))
        .collect()
}

/// The groups of letters for a layout.
fn letters_of(layout: LayoutEnum, words: &[String]) -> Vec<PracticeGroupValueObject> {
    let [top, home, bottom] = layout.rows();
    let [left, right] = layout.hands();
    let every = [top.as_str(), &home, &bottom].concat();
    let rows = [
        (EVERY, every.as_str(), PracticeWordRuleEnum::Holding),
        ("top-row", &top, PracticeWordRuleEnum::MadeOf),
        ("home-row", &home, PracticeWordRuleEnum::MadeOf),
        ("bottom-row", &bottom, PracticeWordRuleEnum::MadeOf),
        ("left-hand", &left, PracticeWordRuleEnum::MadeOf),
        ("right-hand", &right, PracticeWordRuleEnum::MadeOf),
    ];
    groups_of(PracticeKindEnum::Letters, &rows, words)
}

fn groups_of(
    kind: PracticeKindEnum,
    rows: &[GroupRow<'_>],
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
