//! A trained mistake for the page.

use serde::Serialize;
use utoipa::ToSchema;

use crate::adapters::primary::weakspot::http::practice_kind_response::PracticeKindResponse;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// A mistake that is trained.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LadderSpotResponse {
    pub(crate) what: PracticeKindResponse,
    /// The letter, combination, word, digit or symbol itself.
    #[schema(min_length = 1)]
    pub(crate) name: String,
}

impl From<&SpotKeyValueObject> for LadderSpotResponse {
    fn from(spot: &SpotKeyValueObject) -> Self {
        Self {
            what: spot.kind.into(),
            name: spot.name.clone(),
        }
    }
}

#[cfg(test)]
#[path = "ladder_spot_response_test.rs"]
mod ladder_spot_response_test;
