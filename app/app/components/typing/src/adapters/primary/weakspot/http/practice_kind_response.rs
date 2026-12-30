//! What kind of thing a weak spot is.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

/// The kind of practice that trains the spot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PracticeKindResponse {
    Letters,
    Combinations,
    Words,
    Numbers,
    Symbols,
}

impl From<PracticeKindEnum> for PracticeKindResponse {
    fn from(kind: PracticeKindEnum) -> Self {
        match kind {
            PracticeKindEnum::Letters => Self::Letters,
            PracticeKindEnum::Combinations => Self::Combinations,
            PracticeKindEnum::Words => Self::Words,
            PracticeKindEnum::Numbers => Self::Numbers,
            PracticeKindEnum::Symbols => Self::Symbols,
        }
    }
}

#[cfg(test)]
#[path = "practice_kind_response_test.rs"]
mod practice_kind_response_test;
