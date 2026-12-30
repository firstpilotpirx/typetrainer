//! Which letter, combination or word the page asks about.

use clap::ValueEnum;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::statistics_request::{PeriodRequest, StatisticsKindRequest};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The table a spot stands in.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema, ValueEnum)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SpotKindRequest {
    Letters,
    Combinations,
    Words,
}

impl From<SpotKindRequest> for PracticeKindEnum {
    fn from(what: SpotKindRequest) -> Self {
        match what {
            SpotKindRequest::Letters => Self::Letters,
            SpotKindRequest::Combinations => Self::Combinations,
            SpotKindRequest::Words => Self::Words,
        }
    }
}

/// The choice in the address of the call.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpotStatisticsRequest {
    /// The time that is counted; it ends today.
    pub(crate) period: PeriodRequest,
    /// What is counted.
    pub(crate) of: StatisticsKindRequest,
    /// The table it stands in.
    pub(crate) what: SpotKindRequest,
    /// The letter, combination or word itself.
    pub(crate) name: String,
}

impl SpotStatisticsRequest {
    pub(crate) fn spot(&self) -> SpotKeyValueObject {
        SpotKeyValueObject::new(self.what.into(), self.name.clone())
    }
}

#[cfg(test)]
#[path = "spot_statistics_request_test.rs"]
mod spot_statistics_request_test;
