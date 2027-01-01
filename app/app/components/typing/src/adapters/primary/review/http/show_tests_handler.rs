//! `GET /api/statistics/tests`: the tests of a period.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};

use super::test_list_response::TestListResponse;
use crate::adapters::primary::statistics::http::show_statistics_handler::in_background;
use crate::adapters::primary::statistics::http::show_weak_progress_handler::MOST_ROWS;
use crate::adapters::primary::statistics::http::statistics_request::StatisticsRequest;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with the newest tests of a period and the numbers of correction of all of them.
#[utoipa::path(
    get,
    path = "/api/statistics/tests",
    operation_id = "showTests",
    tag = "statistics",
    summary = "List the tests of a period",
    description = "Lists the finished tests or practices of a period that ends today, the newest first and at most 200, with the numbers of correction of all of them.",
    params(StatisticsRequest),
    responses(
        (status = 200, description = "The tests", body = TestListResponse),
        (status = 400, description = "There is no such period or kind", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "The journal cannot be read", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_tests(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Query<StatisticsRequest>, QueryRejection>,
) -> Result<Json<TestListResponse>, ErrorResponse> {
    let Query(StatisticsRequest { period, of }) = request?;
    let list = move || {
        cases
            .statistics
            .tests
            .execute(period.into(), of.into(), Some(MOST_ROWS))
    };
    Ok(Json(in_background(list).await?.into()))
}

#[cfg(test)]
#[path = "show_tests_handler_test.rs"]
mod show_tests_handler_test;
