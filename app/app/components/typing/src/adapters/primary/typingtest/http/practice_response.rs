//! Everything the user can train.

use serde::Serialize;
use utoipa::ToSchema;

use super::practice_group_response::PracticeGroupResponse;
use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

/// The groups of every kind, in the order to show.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PracticeResponse {
    /// All letters, rows and hands.
    pub(crate) letters: Vec<PracticeGroupResponse>,
    /// The most frequent combinations by their number of letters.
    pub(crate) combinations: Vec<PracticeGroupResponse>,
    /// Words by their length.
    pub(crate) words: Vec<PracticeGroupResponse>,
    /// All digits and hands.
    pub(crate) numbers: Vec<PracticeGroupResponse>,
    /// All symbols, punctuation, brackets and signs.
    pub(crate) symbols: Vec<PracticeGroupResponse>,
}

impl From<&[PracticeGroupValueObject]> for PracticeResponse {
    fn from(groups: &[PracticeGroupValueObject]) -> Self {
        Self {
            letters: groups_of(PracticeKindEnum::Letters, groups),
            combinations: groups_of(PracticeKindEnum::Combinations, groups),
            words: groups_of(PracticeKindEnum::Words, groups),
            numbers: groups_of(PracticeKindEnum::Numbers, groups),
            symbols: groups_of(PracticeKindEnum::Symbols, groups),
        }
    }
}

fn groups_of(
    kind: PracticeKindEnum,
    groups: &[PracticeGroupValueObject],
) -> Vec<PracticeGroupResponse> {
    groups
        .iter()
        .filter(|group| group.kind() == kind)
        .map(PracticeGroupResponse::from)
        .collect()
}

#[cfg(test)]
#[path = "practice_response_test.rs"]
mod practice_response_test;
