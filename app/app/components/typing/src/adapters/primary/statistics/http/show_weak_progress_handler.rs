//! `GET /api/statistics/weak`: the progress of the weak spots.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};

use super::show_statistics_handler::in_background;
use super::weak_progress_request::WeakProgressRequest;
use super::weak_progress_response::WeakProgressResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// How many rows a list of the page holds at most.
pub(crate) const MOST_ROWS: usize = 200;

/// Answers with the weak letters, combinations and words of a period.
#[utoipa::path(
    get,
    path = "/api/statistics/weak",
    operation_id = "showWeakProgress",
    tag = "statistics",
    summary = "Show the progress of the weak spots",
    description = "Tells which letters, combinations and words were weak by mistakes in a period that ends today, as they stood at the end of each day, and what became of them. Tests and practice count together. Each list has at most 200 rows.",
    params(WeakProgressRequest),
    responses(
        (status = 200, description = "The weak spots", body = WeakProgressResponse),
        (status = 400, description = "There is no such period", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "The journal cannot be read", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_weak_progress(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Query<WeakProgressRequest>, QueryRejection>,
) -> Result<Json<WeakProgressResponse>, ErrorResponse> {
    let Query(WeakProgressRequest { period }) = request?;
    let count = move || {
        cases
            .statistics
            .weak
            .execute(period.into(), Some(MOST_ROWS))
    };
    Ok(Json(in_background(count).await?.into()))
}

#[cfg(test)]
#[path = "show_weak_progress_handler_test.rs"]
mod show_weak_progress_handler_test;
