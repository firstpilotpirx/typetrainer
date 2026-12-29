//! What practice by mistakes would train.

use serde::Serialize;
use utoipa::ToSchema;

use super::group_mistakes_response::GroupMistakesResponse;
use super::spot_list_response::SpotListResponse;
use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;

/// The mistakes in the groups of every kind, in the order to show.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MistakesResponse {
    pub(crate) letters: Vec<GroupMistakesResponse>,
    pub(crate) combinations: Vec<GroupMistakesResponse>,
    pub(crate) words: Vec<GroupMistakesResponse>,
    pub(crate) numbers: Vec<GroupMistakesResponse>,
    pub(crate) symbols: Vec<GroupMistakesResponse>,
}

impl From<&[(&PracticeGroupValueObject, SpotListValueObject)]> for MistakesResponse {
    fn from(groups: &[(&PracticeGroupValueObject, SpotListValueObject)]) -> Self {
        let of = |kind: PracticeKindEnum| {
            let of_kind = groups.iter().filter(|(group, _)| group.kind() == kind);
            let told = of_kind.map(|(group, mistakes)| GroupMistakesResponse {
                id: group.id().to_owned(),
                mistakes: SpotListResponse::from(mistakes),
            });
            told.collect()
        };
        Self {
            letters: of(PracticeKindEnum::Letters),
            combinations: of(PracticeKindEnum::Combinations),
            words: of(PracticeKindEnum::Words),
            numbers: of(PracticeKindEnum::Numbers),
            symbols: of(PracticeKindEnum::Symbols),
        }
    }
}

#[cfg(test)]
#[path = "mistakes_response_test.rs"]
mod mistakes_response_test;
