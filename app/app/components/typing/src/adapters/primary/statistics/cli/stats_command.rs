//! `typetrainer stats`: prints the answers of the statistics calls as JSON.

use std::io::{self, ErrorKind, Write};

use serde::Serialize;

use super::stats_error::StatsError;
use super::stats_request::{StatsRequest, StatsWishRequest};
use crate::adapters::primary::review::http::test_list_response::TestListResponse;
use crate::adapters::primary::statistics::http::spot_statistics_response::SpotStatisticsResponse;
use crate::adapters::primary::statistics::http::statistics_response::StatisticsResponse;
use crate::adapters::primary::statistics::http::weak_progress_response::WeakProgressResponse;
use crate::core::application::statistics_use_cases::StatisticsUseCases;

/// Prints the statistics without a running trainer.
#[derive(Debug)]
pub struct StatsCommand {
    statistics: StatisticsUseCases,
}

impl StatsCommand {
    pub(crate) fn new(statistics: StatisticsUseCases) -> Self {
        Self { statistics }
    }

    /// Prints one line of JSON.
    ///
    /// # Errors
    ///
    /// Fails when the journal cannot be read or the line cannot be written.
    pub fn run(&self, request: &StatsRequest, out: &mut dyn Write) -> Result<(), StatsError> {
        let line = self.line(request)?;
        Ok(print(out, &line)?)
    }

    /// The JSON the call of the same wish answers with.
    fn line(&self, request: &StatsRequest) -> Result<String, StatsError> {
        let (period, limit) = (request.period.into(), request.limit);
        let StatisticsUseCases {
            typing,
            weak,
            tests,
        } = &self.statistics;
        let line = match &request.wish {
            StatsWishRequest::Typing(of) => {
                let statistics = typing.execute(period, (*of).into(), limit)?;
                json(&StatisticsResponse::from(statistics))
            }
            StatsWishRequest::Spot(of, spot) => {
                let progress = typing.execute_for_spot(period, (*of).into(), spot)?;
                json(&SpotStatisticsResponse::from(progress))
            }
            StatsWishRequest::Weak => {
                let progress = weak.execute(period, limit)?;
                json(&WeakProgressResponse::from(progress))
            }
            StatsWishRequest::Tests(of) => {
                let list = tests.execute(period, (*of).into(), limit)?;
                json(&TestListResponse::from(list))
            }
        };
        Ok(line?)
    }
}

fn json(answer: &impl Serialize) -> io::Result<String> {
    Ok(serde_json::to_string(answer)?)
}

/// A reader that has enough and closes the stream is no failure.
fn print(out: &mut dyn Write, line: &str) -> io::Result<()> {
    match writeln!(out, "{line}").and_then(|()| out.flush()) {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        written => written,
    }
}

#[cfg(test)]
#[path = "stats_command_test.rs"]
mod stats_command_test;
