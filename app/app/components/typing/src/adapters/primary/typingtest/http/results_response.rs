//! The results the page shows.

use serde::Serialize;
use utoipa::ToSchema;

use super::speed_point_response::SpeedPointResponse;
use crate::core::domain::typing_result_value_object::TypingResultValueObject;

const THOUSAND: f64 = 1_000.0;

/// How the user typed one test.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ResultsResponse {
    /// Words per minute.
    #[schema(minimum = 0)]
    pub(crate) speed: f64,
    /// Percent of the letter presses that were right.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) accuracy: f64,
    /// Percent; 100 for an even speed.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) consistency: f64,
    /// The speed during the test, a point per 5 seconds.
    pub(crate) speed_by_time: Vec<SpeedPointResponse>,
}

impl From<&TypingResultValueObject> for ResultsResponse {
    fn from(result: &TypingResultValueObject) -> Self {
        Self {
            speed: from_thousandths(result.speed),
            accuracy: from_thousandths(result.accuracy),
            consistency: from_thousandths(result.consistency),
            speed_by_time: result
                .speed_by_time
                .iter()
                .map(SpeedPointResponse::from)
                .collect(),
        }
    }
}

pub(crate) fn from_thousandths(number: u32) -> f64 {
    f64::from(number) / THOUSAND
}

#[cfg(test)]
#[path = "results_response_test.rs"]
mod results_response_test;
