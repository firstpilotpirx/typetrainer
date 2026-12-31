//! How far a mistake came, for the results.

use serde::Serialize;
use utoipa::ToSchema;

use super::ladder_line_response::LadderStepResponse;
use crate::adapters::primary::weakspot::http::practice_kind_response::PracticeKindResponse;
use crate::core::domain::ladder::trained_mistake_value_object::TrainedMistakeValueObject;

/// A trained mistake with at least one finished line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrainedMistakeResponse {
    pub(crate) what: PracticeKindResponse,
    /// The letter, combination, word, digit or symbol itself.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// The share of right letters in its first line, in thousandths of a percent.
    #[schema(minimum = 0, maximum = 100_000)]
    pub(crate) first_right: u32,
    /// The same for its last line, or for the line it passed with.
    #[schema(minimum = 0, maximum = 100_000)]
    pub(crate) last_right: u32,
    /// The step it is at.
    pub(crate) step: LadderStepResponse,
    /// Whether it passed all steps.
    pub(crate) passed: bool,
}

impl TrainedMistakeResponse {
    /// The answer for every mistake, in the same order.
    pub(crate) fn each(trained: &[TrainedMistakeValueObject]) -> Vec<Self> {
        trained.iter().map(Self::from).collect()
    }
}

impl From<&TrainedMistakeValueObject> for TrainedMistakeResponse {
    fn from(trained: &TrainedMistakeValueObject) -> Self {
        Self {
            what: trained.spot.kind.into(),
            name: trained.spot.name.clone(),
            first_right: trained.first_right,
            last_right: trained.last_right,
            step: trained.step.into(),
            passed: trained.passed,
        }
    }
}

#[cfg(test)]
#[path = "trained_mistake_response_test.rs"]
mod trained_mistake_response_test;
