//! The weak spots of one card or group.

use serde::Serialize;
use utoipa::ToSchema;

use super::weak_spot_response::WeakSpotResponse;
use crate::core::domain::weakspot::spot_list_state_enum::SpotListStateEnum;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;

/// Whether there are weak spots: `none` with enough samples, `too_few` without them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SpotListStateResponse {
    Found,
    None,
    TooFew,
}

impl From<SpotListStateEnum> for SpotListStateResponse {
    fn from(state: SpotListStateEnum) -> Self {
        match state {
            SpotListStateEnum::Found => Self::Found,
            SpotListStateEnum::NoSpot => Self::None,
            SpotListStateEnum::TooFew => Self::TooFew,
        }
    }
}

/// Up to 3 weak spots.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpotListResponse {
    pub(crate) state: SpotListStateResponse,
    /// The weakest first; only a list in the state `found` has any.
    #[schema(max_items = 3)]
    pub(crate) spots: Vec<WeakSpotResponse>,
}

impl From<&SpotListValueObject> for SpotListResponse {
    fn from(list: &SpotListValueObject) -> Self {
        Self {
            state: list.state().into(),
            spots: list.spots().iter().map(WeakSpotResponse::from).collect(),
        }
    }
}

#[cfg(test)]
#[path = "spot_list_response_test.rs"]
mod spot_list_response_test;
