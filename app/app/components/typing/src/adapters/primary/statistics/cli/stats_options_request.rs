//! The options of `typetrainer stats` as they were typed.

use clap::{Args, ValueEnum};

use crate::adapters::primary::statistics::http::spot_statistics_request::SpotKindRequest;
use crate::adapters::primary::statistics::http::statistics_request::{
    PeriodRequest, StatisticsKindRequest,
};

/// What of the statistics is printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum StatsViewRequest {
    /// Speed, accuracy and consistency, and the tables of letters, combinations and words.
    Typing,
    /// How the weak letters, combinations and words get learned; tests and practice together.
    Weak,
    /// The tests, the newest first, and how their mistakes were corrected.
    Tests,
}

/// Every option; not all of them go together.
#[derive(Debug, Args)]
pub(crate) struct StatsOptionsRequest {
    /// What to print.
    #[arg(long, value_enum, default_value = "typing")]
    pub(super) view: StatsViewRequest,
    /// The time that is counted; it ends today. A week is the last 7 days, a month the last 30, a
    /// year this month and the 11 before it.
    #[arg(long, value_enum, default_value = "month")]
    pub(super) period: PeriodRequest,
    /// Count normal tests or practice; not with `--view weak`, which counts both together
    /// [default: tests]
    #[arg(long, value_enum)]
    pub(super) of: Option<StatisticsKindRequest>,
    /// Show the progress of one letter, combination or word: the table it stands in. Only with
    /// `--view typing`.
    #[arg(long, value_enum, requires = "name")]
    pub(super) what: Option<SpotKindRequest>,
    /// The letter, combination or word itself.
    #[arg(long, requires = "what")]
    pub(super) name: Option<String>,
    /// How many rows of each table to print, the worst or the newest first; 0 prints all. One
    /// letter, combination or word has no tables.
    #[arg(long, default_value_t = 20)]
    pub(super) rows: usize,
}

#[cfg(test)]
#[path = "stats_options_request_test.rs"]
mod stats_options_request_test;
