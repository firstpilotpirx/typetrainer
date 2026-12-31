//! A step the page sends back.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;

/// The step of a line the trainer gave.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LadderStepRequest {
    Keys,
    Combinations,
    Words,
    Mixed,
}

impl From<LadderStepRequest> for LadderStepEnum {
    fn from(step: LadderStepRequest) -> Self {
        match step {
            LadderStepRequest::Keys => Self::Keys,
            LadderStepRequest::Combinations => Self::Combinations,
            LadderStepRequest::Words => Self::Words,
            LadderStepRequest::Mixed => Self::Mixed,
        }
    }
}

#[cfg(test)]
#[path = "ladder_step_request_test.rs"]
mod ladder_step_request_test;
