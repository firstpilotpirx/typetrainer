//! A mistake the page names.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::adapters::primary::typingtest::http::practice_request::PracticeKindRequest;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// A mistake to train.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LadderSpotRequest {
    pub(crate) what: PracticeKindRequest,
    /// The letter, combination, word, digit or symbol itself.
    #[schema(min_length = 1)]
    pub(crate) name: String,
}

impl From<LadderSpotRequest> for SpotKeyValueObject {
    fn from(request: LadderSpotRequest) -> Self {
        Self::new(request.what.into(), request.name)
    }
}

#[cfg(test)]
#[path = "ladder_spot_request_test.rs"]
mod ladder_spot_request_test;
