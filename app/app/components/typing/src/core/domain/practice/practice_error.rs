//! Why a practice cannot be given.

/// What is wrong with the chosen practice.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PracticeError {
    #[error("there is no group \"{group}\" in this practice")]
    UnknownGroup { group: String },
    #[error("\"{item}\" is not in the group \"{group}\"")]
    OutsideGroup { item: String, group: String },
    #[error("numbers and symbols have no capital letters")]
    NoCapitals,
    #[error("the word list has no such word")]
    NoWord,
    #[error("the group \"{group}\" has no weak spot by mistakes")]
    NoMistakes { group: String },
    #[error("there is no weak spot to practise now")]
    NoWeakSpot,
    #[error("spots names at least one mistake")]
    NoSpot,
    #[error("spots names \"{item}\" twice")]
    SpotTwice { item: String },
    #[error("the word list has no \"{item}\" to practise")]
    NotInWords { item: String },
}

#[cfg(test)]
#[path = "practice_error_test.rs"]
mod practice_error_test;
