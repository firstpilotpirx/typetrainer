//! The practice the user chose.

use super::practice_error::PracticeError;
use super::practice_kind_enum::PracticeKindEnum;

/// What to train; without single items the whole group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticeChoiceValueObject {
    kind: PracticeKindEnum,
    group: String,
    chosen: Vec<String>,
    capitals: bool,
}

impl PracticeChoiceValueObject {
    /// A choice whose group and items are not compared with the word list yet.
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
        })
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
