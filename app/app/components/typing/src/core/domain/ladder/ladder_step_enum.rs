//! The steps from the movement to the word.

/// One step of practice of a mistake; the first one is the easiest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LadderStepEnum {
    Keys,
    Combinations,
    Words,
    Mixed,
}

impl LadderStepEnum {
    /// The step after this one; the last stays.
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Keys => Self::Combinations,
            Self::Combinations => Self::Words,
            Self::Words | Self::Mixed => Self::Mixed,
        }
    }

    /// The step before this one; the first stays.
    pub(crate) fn back(self) -> Self {
        match self {
            Self::Keys | Self::Combinations => Self::Keys,
            Self::Words => Self::Combinations,
            Self::Mixed => Self::Words,
        }
    }
}

#[cfg(test)]
#[path = "ladder_step_enum_test.rs"]
mod ladder_step_enum_test;
