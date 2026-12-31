//! The mistakes one choice of practice trains.

use serde::Serialize;
use utoipa::ToSchema;

use crate::adapters::primary::weakspot::http::practice_kind_response::PracticeKindResponse;
use crate::adapters::primary::weakspot::http::spot_list_response::SpotListStateResponse;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;
use crate::core::domain::weakspot::weak_spot_value_object::WeakSpotValueObject;

/// A mistake practice would train.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MistakeResponse {
    pub(crate) what: PracticeKindResponse,
    /// The letter, combination, word, digit or symbol itself.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// The share of right ones in thousandths of a percent.
    #[schema(minimum = 0, maximum = 100_000)]
    pub(crate) right: u32,
}

/// The mistakes in the order to show.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MistakeListResponse {
    pub(crate) state: SpotListStateResponse,
    /// By kind, the worst first; only a list in the state `found` has any.
    pub(crate) mistakes: Vec<MistakeResponse>,
}

impl From<&WeakSpotValueObject> for MistakeResponse {
    fn from(spot: &WeakSpotValueObject) -> Self {
        Self {
            what: spot.kind().into(),
            name: spot.name().to_owned(),
            right: spot.right(),
        }
    }
}

impl From<SpotListValueObject> for MistakeListResponse {
    fn from(list: SpotListValueObject) -> Self {
        Self {
            state: list.state().into(),
            mistakes: list.spots().iter().map(MistakeResponse::from).collect(),
        }
    }
}

#[cfg(test)]
#[path = "mistake_list_response_test.rs"]
mod mistake_list_response_test;
