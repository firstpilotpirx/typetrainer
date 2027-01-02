//! What the user asks on the command line.

use clap::error::ErrorKind;
use clap::{ArgMatches, Args, Command, FromArgMatches};

use super::stats_options_request::{StatsOptionsRequest, StatsViewRequest};
use crate::adapters::primary::statistics::http::statistics_request::{
    PeriodRequest, StatisticsKindRequest,
};
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// What is printed, with the options that go with it.
#[derive(Debug, Clone)]
pub(crate) enum StatsWishRequest {
    Typing(StatisticsKindRequest),
    /// One letter, combination or word.
    Spot(StatisticsKindRequest, SpotKeyValueObject),
    Weak,
    Tests(StatisticsKindRequest),
}

/// The question of `typetrainer stats`; options that do not go together make none.
#[derive(Debug, Clone)]
pub struct StatsRequest {
    pub(crate) period: PeriodRequest,
    pub(crate) wish: StatsWishRequest,
    /// How many rows each table keeps; all without a limit.
    pub(crate) limit: Option<usize>,
}

impl TryFrom<StatsOptionsRequest> for StatsRequest {
    type Error = clap::Error;

    fn try_from(options: StatsOptionsRequest) -> Result<Self, Self::Error> {
        let of = options.of.unwrap_or(StatisticsKindRequest::Tests);
        let spot = options.what.zip(options.name);
        let spot = spot.map(|(what, name)| SpotKeyValueObject::new(what.into(), name));
        let wish = match (options.view, spot) {
            (StatsViewRequest::Typing, None) => StatsWishRequest::Typing(of),
            (StatsViewRequest::Typing, Some(spot)) => StatsWishRequest::Spot(of, spot),
            (StatsViewRequest::Weak | StatsViewRequest::Tests, Some(_)) => {
                return Err(refusal(
                    "--what and --name go only with --view typing, not with weak or tests",
                ));
            }
            (StatsViewRequest::Weak, None) if options.of.is_some() => {
                return Err(refusal(
                    "--of does not go with --view weak: tests and practice count together there",
                ));
            }
            (StatsViewRequest::Weak, None) => StatsWishRequest::Weak,
            (StatsViewRequest::Tests, None) => StatsWishRequest::Tests(of),
        };
        Ok(Self {
            period: options.period,
            wish,
            limit: (options.rows > 0).then_some(options.rows),
        })
    }
}

fn refusal(reason: &str) -> clap::Error {
    clap::Error::raw(ErrorKind::ArgumentConflict, reason)
}

impl FromArgMatches for StatsRequest {
    fn from_arg_matches(matches: &ArgMatches) -> Result<Self, clap::Error> {
        StatsOptionsRequest::from_arg_matches(matches)?.try_into()
    }

    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), clap::Error> {
        *self = Self::from_arg_matches(matches)?;
        Ok(())
    }
}

impl Args for StatsRequest {
    fn augment_args(command: Command) -> Command {
        StatsOptionsRequest::augment_args(command)
    }

    fn augment_args_for_update(command: Command) -> Command {
        StatsOptionsRequest::augment_args_for_update(command)
    }
}

#[cfg(test)]
#[path = "stats_request_test.rs"]
mod stats_request_test;
