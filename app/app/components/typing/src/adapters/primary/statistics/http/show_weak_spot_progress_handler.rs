//! `GET /api/statistics/weak/spot`: the progress of one weak spot.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Query, State};

use super::show_statistics_handler::{QueryRequest, in_background};
use super::weak_spot_progress_request::WeakSpotProgressRequest;
use super::weak_spot_progress_response::WeakSpotProgressResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;

/// Answers with the line of a spot, without a point when it was not typed.
#[utoipa::path(
    get,
    path = "/api/statistics/weak/spot",
    operation_id = "showWeakSpotProgress",
    tag = "statistics",
    summary = "Show the progress of one weak spot",
    description = "Gives the share of right ones of one letter, combination or word of the word list over a period that ends today, tests and practice together.",
    params(WeakSpotProgressRequest),
    responses(
        (status = 200, description = "Its line", body = WeakSpotProgressResponse),
        (status = 400, description = "There is no such period or kind, or no name", body = ErrorResponse),
        ErrorResponse,
    ),
)]
pub(crate) async fn show_weak_spot_progress(
    State(cases): State<Arc<TypingUseCases>>,
    request: QueryRequest<WeakSpotProgressRequest>,
) -> Result<Json<WeakSpotProgressResponse>, ErrorResponse> {
    let Query(request) = request?;
    let count = move || {
        let period = request.period.into();
        cases
            .statistics
            .typing
            .execute_for_spot(period, StatisticsKindEnum::Both, &request.spot())
    };
    Ok(Json(in_background(count).await?.into()))
}

#[cfg(test)]
#[path = "show_weak_spot_progress_handler_test.rs"]
mod show_weak_spot_progress_handler_test;
