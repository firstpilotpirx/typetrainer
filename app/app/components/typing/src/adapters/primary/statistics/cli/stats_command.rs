//! `typetrainer stats`: prints the answers of the statistics calls as JSON.

use std::io::{self, ErrorKind, Write};

use serde::Serialize;

use super::stats_error::StatsError;
use super::stats_request::StatsRequest;
use crate::adapters::primary::statistics::http::spot_statistics_response::SpotStatisticsResponse;
use crate::adapters::primary::statistics::http::statistics_response::StatisticsResponse;
use crate::core::application::show_statistics_use_case::ShowStatisticsUseCase;

/// Prints the statistics without a running trainer.
#[derive(Debug)]
pub struct StatsCommand {
    statistics: ShowStatisticsUseCase,
}

impl StatsCommand {
    pub(crate) fn new(statistics: ShowStatisticsUseCase) -> Self {
        Self { statistics }
    }

    /// Prints one line of JSON.
    ///
    /// # Errors
    ///
    /// Fails when the journal cannot be read or the line cannot be written.
    pub fn run(&self, request: &StatsRequest, out: &mut dyn Write) -> Result<(), StatsError> {
        let (period, of) = (request.period.into(), request.of.into());
        let printed = if let Some(spot) = request.spot() {
            let progress = self.statistics.execute_for_spot(period, of, &spot)?;
            print(out, &SpotStatisticsResponse::from(progress))
        } else {
            let statistics = self.statistics.execute(period, of, request.limit())?;
            print(out, &StatisticsResponse::from(statistics))
        };
        Ok(printed?)
    }
}

/// A reader that has enough and closes the stream is no failure.
fn print(out: &mut dyn Write, answer: &impl Serialize) -> io::Result<()> {
    let text = serde_json::to_string(answer)?;
    match writeln!(out, "{text}").and_then(|()| out.flush()) {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        written => written,
    }
}

#[cfg(test)]
#[path = "stats_command_test.rs"]
mod stats_command_test;
