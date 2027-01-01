//! `GET /api/statistics`: the statistics of a period.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use tokio::task::spawn_blocking;

use super::statistics_request::StatisticsRequest;
use super::statistics_response::StatisticsResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::journal_error::JournalError;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with the numbers, the progress and the tables of a period.
#[utoipa::path(
    get,
    path = "/api/statistics",
    operation_id = "showStatistics",
    tag = "statistics",
    summary = "Show the statistics of a period",
    description = "Counts the finished tests of a period that ends today: their averages, the progress, and the letters, combinations and words with enough samples.",
    params(StatisticsRequest),
    responses(
        (status = 200, description = "The statistics", body = StatisticsResponse),
        (status = 400, description = "There is no such period or kind", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "The journal cannot be read", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_statistics(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Query<StatisticsRequest>, QueryRejection>,
) -> Result<Json<StatisticsResponse>, ErrorResponse> {
    let Query(StatisticsRequest { period, of }) = request?;
    let count = move || {
        cases
            .statistics
            .typing
            .execute(period.into(), of.into(), None)
    };
    let statistics = in_background(count).await?;
    Ok(Json(statistics.into()))
}

/// Reads the journal beside the threads that answer the calls, since that can take seconds.
pub(crate) async fn in_background<T: Send + 'static>(
    count: impl FnOnce() -> Result<T, JournalError> + Send + 'static,
) -> Result<T, ErrorResponse> {
    spawn_blocking(count)
        .await
        .map_err(|error| ErrorResponse::internal(&error))?
        .map_err(|error| ErrorResponse::internal(&error))
}

#[cfg(test)]
#[path = "show_statistics_handler_test.rs"]
mod show_statistics_handler_test;
