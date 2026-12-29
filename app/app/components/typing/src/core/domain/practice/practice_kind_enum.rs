//! What can be trained.

/// The five kinds of practice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PracticeKindEnum {
    Letters,
    Combinations,
    Words,
    Numbers,
    Symbols,
}

impl PracticeKindEnum {
    /// Whether a word of this kind can begin with a capital letter.
    pub(crate) fn has_capitals(self) -> bool {
        match self {
            Self::Letters | Self::Combinations | Self::Words => true,
            Self::Numbers | Self::Symbols => false,
        }
    }
}

#[cfg(test)]
#[path = "practice_kind_enum_test.rs"]
mod practice_kind_enum_test;
