//! One point of the progress.

use serde::Serialize;
use utoipa::ToSchema;

use super::figures_response::{FiguresResponse, accuracy, consistency, record_with_figures};
use super::slot_response::SlotResponse;
use crate::core::domain::statistics::progress_point_value_object::ProgressPointValueObject;

record_with_figures! {
    /// The numbers of a test or of some days in which something was typed.
    ProgressPointResponse {
        /// The start time of the test, or the first date of the days.
        pub(crate) from: String,
        pub(crate) slot: SlotResponse,
    }
}

impl From<ProgressPointValueObject> for ProgressPointResponse {
    fn from(point: ProgressPointValueObject) -> Self {
        let FiguresResponse {
            speed,
            accuracy,
            consistency,
        } = point.figures.into();
        Self {
            from: point.from,
            slot: point.slot.into(),
            speed,
            accuracy,
            consistency,
        }
    }
}

#[cfg(test)]
#[path = "progress_point_response_test.rs"]
mod progress_point_response_test;
