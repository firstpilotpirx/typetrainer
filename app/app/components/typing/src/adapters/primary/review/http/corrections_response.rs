//! The numbers of correction.

use serde::Serialize;
use utoipa::ToSchema;

use crate::adapters::primary::typingtest::http::speed_point_response::from_thousandths;
use crate::core::domain::review::corrections_value_object::CorrectionsValueObject;

/// What mistakes and their corrections cost in a test or in all tests of a period.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CorrectionsResponse {
    pub(crate) mistakes: u32,
    /// How many of them were corrected.
    pub(crate) corrected: u32,
    /// How many of them stayed.
    pub(crate) left: u32,
    /// The erased letters, also those no mistake caused.
    pub(crate) erased: u32,
    /// The time the corrections took.
    #[schema(minimum = 0)]
    pub(crate) seconds: f64,
    /// Percent of the typing time the corrections took.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) share: f64,
}

impl From<CorrectionsValueObject> for CorrectionsResponse {
    fn from(corrections: CorrectionsValueObject) -> Self {
        let time_ms = u32::try_from(corrections.time_ms).unwrap_or(u32::MAX);
        Self {
            mistakes: corrections.mistakes,
            corrected: corrections.corrected,
            left: corrections.left(),
            erased: corrections.erased,
            seconds: from_thousandths(time_ms),
            share: from_thousandths(corrections.share()),
        }
    }
}

#[cfg(test)]
#[path = "corrections_response_test.rs"]
mod corrections_response_test;
