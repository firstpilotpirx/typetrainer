//! One point of the speed chart.

use serde::Serialize;
use utoipa::ToSchema;

use super::results_response::from_thousandths;
use crate::core::domain::speed_point_value_object::SpeedPointValueObject;

/// The speed of the 5 seconds before a moment of the test.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpeedPointResponse {
    /// Whole seconds since the first letter.
    pub(crate) second: u32,
    /// Words per minute.
    #[schema(minimum = 0)]
    pub(crate) speed: f64,
}

impl From<&SpeedPointValueObject> for SpeedPointResponse {
    fn from(point: &SpeedPointValueObject) -> Self {
        Self {
            second: point.second,
            speed: from_thousandths(point.speed),
        }
    }
}

#[cfg(test)]
#[path = "speed_point_response_test.rs"]
mod speed_point_response_test;
