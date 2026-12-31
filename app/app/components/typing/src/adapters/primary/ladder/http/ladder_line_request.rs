//! A line of practice the page sends back.

use serde::Deserialize;
use utoipa::ToSchema;

use super::ladder_step_request::LadderStepRequest;
use crate::adapters::primary::typingtest::http::practice_request::PracticeKindRequest;
use crate::core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// A line the trainer gave.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LadderLineRequest {
    pub(crate) what: PracticeKindRequest,
    /// The mistake it trains.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    pub(crate) step: LadderStepRequest,
    /// The text, word by word.
    #[schema(min_items = 1)]
    pub(crate) words: Vec<String>,
}

impl From<LadderLineRequest> for LadderLineValueObject {
    fn from(request: LadderLineRequest) -> Self {
        Self {
            spot: SpotKeyValueObject::new(request.what.into(), request.name),
            step: request.step.into(),
            words: request.words,
        }
    }
}

#[cfg(test)]
#[path = "ladder_line_request_test.rs"]
mod ladder_line_request_test;
