//! The statistics of a period.

use serde::Serialize;
use utoipa::ToSchema;

use super::figures_response::FiguresResponse;
use super::progress_point_response::ProgressPointResponse;
use super::spot_statistics_response::SpotStatisticsResponse;
use super::spot_table_response::SpotTableResponse;
use crate::core::domain::statistics::statistics_value_object::StatisticsValueObject;

/// How the user typed in a period and what in it is weak.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StatisticsResponse {
    /// How many tests were counted.
    pub(crate) tests: usize,
    /// The averages of the tests of the period; left out without a test.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) now: Option<FiguresResponse>,
    /// The averages of the period of the same length before; left out without a test in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) before: Option<FiguresResponse>,
    /// The progress, the oldest first; without a point where nothing was typed.
    pub(crate) points: Vec<ProgressPointResponse>,
    pub(crate) letters: SpotTableResponse,
    pub(crate) combinations: SpotTableResponse,
    pub(crate) words: SpotTableResponse,
}

impl From<StatisticsValueObject> for StatisticsResponse {
    fn from(statistics: StatisticsValueObject) -> Self {
        let SpotStatisticsResponse {
            now,
            before,
            points,
        } = statistics.progress.into();
        Self {
            tests: statistics.tests,
            now,
            before,
            points,
            letters: SpotTableResponse::from(&statistics.letters),
            combinations: SpotTableResponse::from(&statistics.combinations),
            words: SpotTableResponse::from(&statistics.words),
        }
    }
}

#[cfg(test)]
#[path = "statistics_response_test.rs"]
mod statistics_response_test;
