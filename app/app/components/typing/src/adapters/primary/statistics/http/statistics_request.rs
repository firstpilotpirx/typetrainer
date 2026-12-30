//! Which statistics the page asks for.

use clap::ValueEnum;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;

/// Today, the last 7 days, the last 30 days, this month and the 11 before it, or everything.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema, ValueEnum)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PeriodRequest {
    Day,
    Week,
    Month,
    Year,
    All,
}

impl From<PeriodRequest> for PeriodEnum {
    fn from(period: PeriodRequest) -> Self {
        match period {
            PeriodRequest::Day => Self::Day,
            PeriodRequest::Week => Self::Week,
            PeriodRequest::Month => Self::Month,
            PeriodRequest::Year => Self::Year,
            PeriodRequest::All => Self::All,
        }
    }
}

/// Normal tests or practice.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema, ValueEnum)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StatisticsKindRequest {
    Tests,
    Practice,
}

impl From<StatisticsKindRequest> for StatisticsKindEnum {
    fn from(of: StatisticsKindRequest) -> Self {
        match of {
            StatisticsKindRequest::Tests => Self::Tests,
            StatisticsKindRequest::Practice => Self::Practice,
        }
    }
}

/// The choice in the address of the call.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(crate) struct StatisticsRequest {
    /// The time that is counted; it ends today.
    pub(crate) period: PeriodRequest,
    /// What is counted.
    pub(crate) of: StatisticsKindRequest,
}

#[cfg(test)]
#[path = "statistics_request_test.rs"]
mod statistics_request_test;
