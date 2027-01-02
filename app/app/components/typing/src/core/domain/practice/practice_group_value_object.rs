//! A group of things to train together.

use super::practice_error::PracticeError;
use super::practice_kind_enum::PracticeKindEnum;
use super::practice_word_rule_enum::PracticeWordRuleEnum;

/// Letters, combinations, digits or symbols under one name; a group of words has no items.
#[derive(Debug, Clone)]
pub(crate) struct PracticeGroupValueObject {
    kind: PracticeKindEnum,
    id: String,
    items: Vec<String>,
    rule: PracticeWordRuleEnum,
    available: bool,
}

impl PracticeGroupValueObject {
    /// The group for a word list; without a word that fits it is not available.
    pub(crate) fn new(
        kind: PracticeKindEnum,
        id: &str,
        items: Vec<String>,
        rule: PracticeWordRuleEnum,
        list: &[String],
    ) -> Self {
        let available = !rule.words(list, &items, &items).is_empty();
        Self {
            kind,
            id: id.to_owned(),
            items,
            rule,
            available,
        }
    }

    pub(crate) fn kind(&self) -> PracticeKindEnum {
        self.kind
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn items(&self) -> &[String] {
        &self.items
    }

    /// Whether the word list has a word for the group.
    pub(crate) fn available(&self) -> bool {
        self.available
    }

    pub(crate) fn is(&self, kind: PracticeKindEnum, id: &str) -> bool {
        self.kind == kind && self.id == id
    }

    /// Whether a spot of the kind belongs to the group. For combinations only the size counts, so
    /// a rare one belongs too.
    pub(crate) fn takes(&self, name: &str) -> bool {
        match self.kind {
            PracticeKindEnum::Letters | PracticeKindEnum::Numbers | PracticeKindEnum::Symbols => {
                self.items.iter().any(|item| item == name)
            }
            PracticeKindEnum::Combinations => self.id == name.chars().count().to_string(),
            PracticeKindEnum::Words => !self.rule.words(&[name.to_owned()], &[], &[]).is_empty(),
        }
    }

    /// The chosen items, or all of the group when none is chosen.
    pub(crate) fn trained<'a>(
        &'a self,
        chosen: &'a [String],
    ) -> Result<&'a [String], PracticeError> {
        if let Some(item) = chosen.iter().find(|item| !self.items.contains(item)) {
            return Err(PracticeError::OutsideGroup {
                item: item.clone(),
                group: self.id.clone(),
            });
        }
        Ok(if chosen.is_empty() {
            &self.items
        } else {
            chosen
        })
    }

    /// The lists to look for a word of the group in, the closest to it first.
    pub(crate) fn word_lists(&self, list: &[String]) -> Vec<Vec<String>> {
        self.rule.word_lists(list, &self.items)
    }

    /// The words of the list for the trained items; there is at least one.
    pub(crate) fn words(
        &self,
        list: &[String],
        trained: &[String],
    ) -> Result<Vec<String>, PracticeError> {
        let words = self.rule.words(list, &self.items, trained);
        if !self.available || words.is_empty() {
            return Err(PracticeError::NoWord);
        }
        Ok(words)
    }
}

#[cfg(test)]
#[path = "practice_group_value_object_test.rs"]
mod practice_group_value_object_test;
