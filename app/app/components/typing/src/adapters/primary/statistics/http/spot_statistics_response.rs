//! The progress of one letter, combination or word.

use serde::Serialize;
use utoipa::ToSchema;

use super::figures_response::FiguresResponse;
use super::progress_point_response::ProgressPointResponse;
use crate::core::domain::statistics::progress_value_object::ProgressValueObject;

/// How it went over a period.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpotStatisticsResponse {
    /// The numbers of the period; left out when it was not typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) now: Option<FiguresResponse>,
    /// The numbers of the period of the same length before; left out when it was not typed then.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) before: Option<FiguresResponse>,
    /// The progress, the oldest first; without a point where it was not typed.
    pub(crate) points: Vec<ProgressPointResponse>,
}

impl From<ProgressValueObject> for SpotStatisticsResponse {
    fn from(progress: ProgressValueObject) -> Self {
        let points = progress.points.into_iter();
        Self {
            now: progress.now.map(FiguresResponse::from),
            before: progress.before.map(FiguresResponse::from),
            points: points.map(ProgressPointResponse::from).collect(),
        }
    }
}

#[cfg(test)]
#[path = "spot_statistics_response_test.rs"]
mod spot_statistics_response_test;
