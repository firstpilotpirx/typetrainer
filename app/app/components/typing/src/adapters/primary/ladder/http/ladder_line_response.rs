//! A line of practice for the page.

use serde::Serialize;
use utoipa::ToSchema;

use crate::adapters::primary::weakspot::http::practice_kind_response::PracticeKindResponse;
use crate::core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;

/// The step of a line, from single keys to words mixed with others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LadderStepResponse {
    Keys,
    Combinations,
    Words,
    Mixed,
}

impl From<LadderStepEnum> for LadderStepResponse {
    fn from(step: LadderStepEnum) -> Self {
        match step {
            LadderStepEnum::Keys => Self::Keys,
            LadderStepEnum::Combinations => Self::Combinations,
            LadderStepEnum::Words => Self::Words,
            LadderStepEnum::Mixed => Self::Mixed,
        }
    }
}

/// A line of the text and what it trains.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LadderLineResponse {
    pub(crate) what: PracticeKindResponse,
    /// The mistake it trains.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    pub(crate) step: LadderStepResponse,
    /// The text, word by word.
    #[schema(min_items = 1)]
    pub(crate) words: Vec<String>,
}

impl From<&LadderLineValueObject> for LadderLineResponse {
    fn from(line: &LadderLineValueObject) -> Self {
        Self {
            what: line.spot.kind.into(),
            name: line.spot.name.clone(),
            step: line.step.into(),
            words: line.words.clone(),
        }
    }
}

#[cfg(test)]
#[path = "ladder_line_response_test.rs"]
mod ladder_line_response_test;
