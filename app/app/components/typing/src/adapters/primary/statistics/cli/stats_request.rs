//! What the user asks on the command line.

use clap::Args;

use crate::adapters::primary::statistics::http::spot_statistics_request::SpotKindRequest;
use crate::adapters::primary::statistics::http::statistics_request::{
    PeriodRequest, StatisticsKindRequest,
};
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The options of `typetrainer stats`.
#[derive(Debug, Clone, Args)]
pub struct StatsRequest {
    /// The time that is counted; it ends today. A week is the last 7 days, a month the last 30, a
    /// year this month and the 11 before it.
    #[arg(long, value_enum, default_value = "month")]
    pub(crate) period: PeriodRequest,
    /// Count normal tests or practice.
    #[arg(long, value_enum, default_value = "tests")]
    pub(crate) of: StatisticsKindRequest,
    /// Show the progress of one letter, combination or word: the table it stands in.
    #[arg(long, value_enum, requires = "name")]
    pub(crate) what: Option<SpotKindRequest>,
    /// The letter, combination or word itself.
    #[arg(long, requires = "what")]
    pub(crate) name: Option<String>,
    /// How many rows of each table to print, the worst first; 0 prints all. One letter,
    /// combination or word has no tables.
    #[arg(long, default_value_t = 20)]
    pub(crate) rows: usize,
}

impl StatsRequest {
    /// The one letter, combination or word that is asked for.
    pub(crate) fn spot(&self) -> Option<SpotKeyValueObject> {
        let (what, name) = (self.what?, self.name.clone()?);
        Some(SpotKeyValueObject::new(what.into(), name))
    }

    /// How many rows a table keeps; all without a limit.
    pub(crate) fn limit(&self) -> Option<usize> {
        (self.rows > 0).then_some(self.rows)
    }
}

#[cfg(test)]
#[path = "stats_request_test.rs"]
mod stats_request_test;
