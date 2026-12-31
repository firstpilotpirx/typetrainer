//! What practice of mistakes would train.

use serde::Serialize;
use utoipa::ToSchema;

use super::mistake_list_response::MistakeListResponse;
use crate::core::domain::ladder::ladder_wish_enum::LadderWishEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;

/// The mistakes of every choice.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MistakePracticeResponse {
    /// Letters, combinations and words together.
    pub(crate) all: MistakeListResponse,
    pub(crate) letters: MistakeListResponse,
    pub(crate) combinations: MistakeListResponse,
    pub(crate) words: MistakeListResponse,
    pub(crate) numbers: MistakeListResponse,
    pub(crate) symbols: MistakeListResponse,
}

impl MistakePracticeResponse {
    /// The answer when `pick` gives the mistakes of a choice.
    pub(crate) fn of(pick: impl Fn(LadderWishEnum) -> SpotListValueObject) -> Self {
        let kind = |kind| pick(LadderWishEnum::Kind(kind)).into();
        Self {
            all: pick(LadderWishEnum::All).into(),
            letters: kind(PracticeKindEnum::Letters),
            combinations: kind(PracticeKindEnum::Combinations),
            words: kind(PracticeKindEnum::Words),
            numbers: kind(PracticeKindEnum::Numbers),
            symbols: kind(PracticeKindEnum::Symbols),
        }
    }
}

#[cfg(test)]
#[path = "mistake_practice_response_test.rs"]
mod mistake_practice_response_test;
