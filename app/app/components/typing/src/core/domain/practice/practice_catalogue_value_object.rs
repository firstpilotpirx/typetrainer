//! Everything the user can train with one word list.

use std::collections::BTreeSet;

use super::frequent_combinations_domain_service::FrequentCombinationsDomainService;
use super::practice_choice_value_object::PracticeChoiceValueObject;
use super::practice_error::PracticeError;
use super::practice_group_value_object::PracticeGroupValueObject;
use super::practice_kind_enum::PracticeKindEnum;
use super::practice_word_rule_enum::PracticeWordRuleEnum;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// The name of a group, its items one by one, and the rule for its words.
type GroupRow = (&'static str, &'static str, PracticeWordRuleEnum);

const LETTERS: [GroupRow; 6] = [
    (
        "all",
        "qwertyuiopasdfghjklzxcvbnm",
        PracticeWordRuleEnum::Holding,
    ),
    ("top-row", "qwertyuiop", PracticeWordRuleEnum::MadeOf),
    ("home-row", "asdfghjkl", PracticeWordRuleEnum::MadeOf),
    ("bottom-row", "zxcvbnm", PracticeWordRuleEnum::MadeOf),
    ("left-hand", "qwertasdfgzxcvb", PracticeWordRuleEnum::MadeOf),
    ("right-hand", "yuiophjklnm", PracticeWordRuleEnum::MadeOf),
];
const COMBINATION_SIZES: [usize; 4] = [2, 3, 4, 5];
const WORDS: [GroupRow; 4] = [
    ("all", "", PracticeWordRuleEnum::Every),
    ("short", "", PracticeWordRuleEnum::OfLength(1, 4)),
    ("medium", "", PracticeWordRuleEnum::OfLength(5, 7)),
    ("long", "", PracticeWordRuleEnum::OfLength(8, usize::MAX)),
];
const NUMBERS: [GroupRow; 3] = [
    ("all", "1234567890", PracticeWordRuleEnum::Every),
    ("left-hand", "12345", PracticeWordRuleEnum::Every),
    ("right-hand", "67890", PracticeWordRuleEnum::Every),
];
const SYMBOLS: [GroupRow; 4] = [
    (
        "all",
        ".,;:!?'\"-()[]{}<>@#$%&*_+=/\\|~^`",
        PracticeWordRuleEnum::Every,
    ),
    ("punctuation", ".,;:!?'\"-", PracticeWordRuleEnum::Every),
    ("brackets", "()[]{}<>", PracticeWordRuleEnum::Every),
    ("signs", "@#$%&*_+=/\\|~^`", PracticeWordRuleEnum::Every),
];

/// The groups of every kind and the words of the list in small letters.
#[derive(Debug)]
pub(crate) struct PracticeCatalogueValueObject {
    words: Vec<String>,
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
        let mut groups = groups_of(PracticeKindEnum::Letters, &LETTERS, &words);
        groups.extend(COMBINATION_SIZES.map(|letters| {
            PracticeGroupValueObject::new(
                PracticeKindEnum::Combinations,
                &letters.to_string(),
                FrequentCombinationsDomainService::find(&words, letters),
                PracticeWordRuleEnum::Holding,
                &words,
            )
        }));
        groups.extend(groups_of(PracticeKindEnum::Words, &WORDS, &words));
        groups.extend(groups_of(PracticeKindEnum::Numbers, &NUMBERS, &words));
        groups.extend(groups_of(PracticeKindEnum::Symbols, &SYMBOLS, &words));
        Self { words, groups }
    }

    pub(crate) fn groups(&self) -> &[PracticeGroupValueObject] {
        &self.groups
    }

    /// The items a choice trains and the words of the list for them.
    pub(crate) fn find<'a>(
        &'a self,
        choice: &'a PracticeChoiceValueObject,
    ) -> Result<(&'a [String], Vec<String>), PracticeError> {
        let group = self
            .groups
            .iter()
            .find(|group| group.is(choice.kind(), choice.group()))
            .ok_or_else(|| PracticeError::UnknownGroup {
                group: choice.group().to_owned(),
            })?;
        let trained = group.trained(choice.chosen())?;
        Ok((trained, group.words(&self.words, trained)?))
    }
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
