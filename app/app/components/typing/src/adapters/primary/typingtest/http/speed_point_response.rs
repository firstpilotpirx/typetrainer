//! One point of the speed chart.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::speed_point_value_object::SpeedPointValueObject;

const THOUSAND: f64 = 1_000.0;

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

/// A figure of the results, which are counted in thousandths.
pub(crate) fn from_thousandths(number: u32) -> f64 {
    f64::from(number) / THOUSAND
}

#[cfg(test)]
#[path = "speed_point_response_test.rs"]
mod speed_point_response_test;
