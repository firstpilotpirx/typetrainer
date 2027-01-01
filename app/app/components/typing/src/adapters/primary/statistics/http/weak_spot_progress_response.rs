//! The progress of one weak spot.

use serde::Serialize;
use utoipa::ToSchema;

use super::slot_response::SlotResponse;
use crate::adapters::primary::typingtest::http::speed_point_response::from_thousandths;
use crate::core::domain::statistics::progress_point_value_object::ProgressPointValueObject;
use crate::core::domain::statistics::progress_value_object::ProgressValueObject;

/// How it went in a test or in some days in which it was typed.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakSpotPointResponse {
    /// The start time of the test, or the first date of the days.
    pub(crate) from: String,
    pub(crate) slot: SlotResponse,
    /// Percent of the right ones.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) right: f64,
}

impl From<ProgressPointValueObject> for WeakSpotPointResponse {
    fn from(point: ProgressPointValueObject) -> Self {
        Self {
            from: point.from,
            slot: point.slot.into(),
            right: from_thousandths(point.figures.accuracy),
        }
    }
}

/// Its share of right ones over a period, tests and practice together.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakSpotProgressResponse {
    /// The oldest first; without a point where it was not typed.
    pub(crate) points: Vec<WeakSpotPointResponse>,
}

impl From<ProgressValueObject> for WeakSpotProgressResponse {
    fn from(progress: ProgressValueObject) -> Self {
        Self {
            points: progress.points.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
#[path = "weak_spot_progress_response_test.rs"]
mod weak_spot_progress_response_test;
