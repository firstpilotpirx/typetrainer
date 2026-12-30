//! One weak spot for the page.

use serde::Serialize;
use utoipa::ToSchema;

use super::practice_kind_response::PracticeKindResponse;
use crate::core::domain::weakspot::weak_spot_value_object::WeakSpotValueObject;

/// A letter, combination, word, digit or symbol the user often mistypes or types slowly.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakSpotResponse {
    /// The letter, combination, word, digit or symbol itself.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    pub(crate) what: PracticeKindResponse,
    /// The id of the group of practice it belongs to.
    pub(crate) group: String,
    /// The share of right ones in thousandths of a percent.
    #[schema(minimum = 0, maximum = 100_000)]
    pub(crate) right: u32,
    /// The time of a letter in milliseconds; left out when none was measured.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) delay_ms: Option<u32>,
}

impl From<&WeakSpotValueObject> for WeakSpotResponse {
    fn from(spot: &WeakSpotValueObject) -> Self {
        Self {
            name: spot.name().to_owned(),
            what: spot.kind().into(),
            group: spot.group(),
            right: spot.right(),
            delay_ms: spot.delay_ms(),
        }
    }
}

#[cfg(test)]
#[path = "weak_spot_response_test.rs"]
mod weak_spot_response_test;
