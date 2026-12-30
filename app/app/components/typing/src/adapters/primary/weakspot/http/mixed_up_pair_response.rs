//! Two mixed up letters for the page.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::weakspot::mixed_up_pair_value_object::MixedUpPairValueObject;

/// A letter of the text and what the user typed for it.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MixedUpPairResponse {
    /// The letter of the text; it can be a space.
    #[schema(min_length = 1)]
    pub(crate) expected: String,
    /// The letter that was typed; it can be a space.
    #[schema(min_length = 1)]
    pub(crate) typed: String,
    /// How often this happened.
    #[schema(minimum = 1)]
    pub(crate) times: u32,
}

impl From<&MixedUpPairValueObject> for MixedUpPairResponse {
    fn from(pair: &MixedUpPairValueObject) -> Self {
        Self {
            expected: pair.expected.to_string(),
            typed: pair.typed.to_string(),
            times: pair.times,
        }
    }
}

#[cfg(test)]
#[path = "mixed_up_pair_response_test.rs"]
mod mixed_up_pair_response_test;
