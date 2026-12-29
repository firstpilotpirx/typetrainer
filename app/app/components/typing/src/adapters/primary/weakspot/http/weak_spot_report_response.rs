//! The report about weak spots for the page.

use serde::Serialize;
use utoipa::ToSchema;

use super::mixed_up_pair_response::MixedUpPairResponse;
use super::spot_list_response::SpotListResponse;
use crate::core::domain::weakspot::weak_spot_report_value_object::WeakSpotReportValueObject;

/// What the user often mistypes, over all tests or in one.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakSpotReportResponse {
    pub(crate) letters: SpotListResponse,
    pub(crate) combinations: SpotListResponse,
    pub(crate) words: SpotListResponse,
    /// Digits and symbols together.
    pub(crate) symbols: SpotListResponse,
    /// The most frequent pairs of mixed up letters.
    #[schema(max_items = 4)]
    pub(crate) mixed_up: Vec<MixedUpPairResponse>,
}

impl From<&WeakSpotReportValueObject> for WeakSpotReportResponse {
    fn from(report: &WeakSpotReportValueObject) -> Self {
        let pairs = report.mixed_up.iter();
        Self {
            letters: SpotListResponse::from(&report.letters),
            combinations: SpotListResponse::from(&report.combinations),
            words: SpotListResponse::from(&report.words),
            symbols: SpotListResponse::from(&report.symbols),
            mixed_up: pairs.map(MixedUpPairResponse::from).collect(),
        }
    }
}

#[cfg(test)]
#[path = "weak_spot_report_response_test.rs"]
mod weak_spot_report_response_test;
