//! `GET /api/statistics/spot`: the progress of one letter, combination or word.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};

use super::show_statistics_handler::in_background;
use super::spot_statistics_request::SpotStatisticsRequest;
use super::spot_statistics_response::SpotStatisticsResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with the numbers and the progress of a spot, without them when it was not typed.
#[utoipa::path(
    get,
    path = "/api/statistics/spot",
    operation_id = "showSpotStatistics",
    tag = "statistics",
    summary = "Show the progress of one letter, combination or word",
    description = "Counts one letter, combination or word of the word list in the finished tests of a period that ends today; one that was not typed has no numbers.",
    params(SpotStatisticsRequest),
    responses(
        (status = 200, description = "Its numbers and progress", body = SpotStatisticsResponse),
        (status = 400, description = "There is no such period, kind or table, or no name", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "The journal cannot be read", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_spot_statistics(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Query<SpotStatisticsRequest>, QueryRejection>,
) -> Result<Json<SpotStatisticsResponse>, ErrorResponse> {
    let Query(request) = request?;
    let progress = in_background(move || {
        let (period, of) = (request.period.into(), request.of.into());
        cases
            .statistics
            .typing
            .execute_for_spot(period, of, &request.spot())
    });
    Ok(Json(progress.await?.into()))
}

#[cfg(test)]
#[path = "show_spot_statistics_handler_test.rs"]
mod show_spot_statistics_handler_test;
