//! What became of a weak spot.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::weakprogress::weak_state_enum::WeakStateEnum;

/// Not weak any more, weak with a larger, a smaller or the same share of right ones, or weak only
/// since the period began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WeakStateResponse {
    Learned,
    Better,
    Worse,
    Same,
    New,
}

impl From<WeakStateEnum> for WeakStateResponse {
    fn from(state: WeakStateEnum) -> Self {
        match state {
            WeakStateEnum::Learned => Self::Learned,
            WeakStateEnum::Better => Self::Better,
            WeakStateEnum::Worse => Self::Worse,
            WeakStateEnum::Same => Self::Same,
            WeakStateEnum::New => Self::New,
        }
    }
}

#[cfg(test)]
#[path = "weak_state_response_test.rs"]
mod weak_state_response_test;
