//! The practice the user chose.

use super::practice_error::PracticeError;
use super::practice_kind_enum::PracticeKindEnum;
use super::practice_way_enum::PracticeWayEnum;

/// What to train; without single items the whole group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticeChoiceValueObject {
    kind: PracticeKindEnum,
    group: String,
    chosen: Vec<String>,
    capitals: bool,
    way: PracticeWayEnum,
}

impl PracticeChoiceValueObject {
    /// A random choice whose group and items are not compared with the word list yet.
    ///
    /// # Errors
    ///
    /// Fails when numbers or symbols are to have capital letters.
    pub fn new(
        kind: PracticeKindEnum,
        group: String,
        chosen: Vec<String>,
        capitals: bool,
    ) -> Result<Self, PracticeError> {
        if capitals && !kind.has_capitals() {
            return Err(PracticeError::NoCapitals);
        }
        Ok(Self {
            kind,
            group,
            chosen,
            capitals,
            way: PracticeWayEnum::Random,
        })
    }

    /// The same choice for practice by the user's mistakes. Its single items are the mistakes,
    /// the worst first; without any the trainer picks them.
    #[must_use]
    pub fn by_mistakes(self) -> Self {
        Self {
            way: PracticeWayEnum::Mistakes,
            ..self
        }
    }

    /// The same choice of these single items.
    pub(crate) fn of_items(self, chosen: Vec<String>) -> Self {
        Self { chosen, ..self }
    }

    #[must_use]
    pub fn way(&self) -> PracticeWayEnum {
        self.way
    }

    #[must_use]
    pub fn kind(&self) -> PracticeKindEnum {
        self.kind
    }

    #[must_use]
    pub fn group(&self) -> &str {
        &self.group
    }

    /// The single items, none for the whole group.
    #[must_use]
    pub fn chosen(&self) -> &[String] {
        &self.chosen
    }

    #[must_use]
    pub fn capitals(&self) -> bool {
        self.capitals
    }
}

#[cfg(test)]
#[path = "practice_choice_value_object_test.rs"]
mod practice_choice_value_object_test;
