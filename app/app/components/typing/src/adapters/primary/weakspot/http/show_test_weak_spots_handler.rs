//! `GET /api/tests/{id}/weak-spots`: the report of one test.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};

use super::weak_spot_report_response::WeakSpotReportResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// Answers with the weak spots of one finished test.
#[utoipa::path(
    get,
    path = "/api/tests/{id}/weak-spots",
    operation_id = "showTestWeakSpots",
    tag = "weak-spots",
    summary = "Show the weak spots of one test",
    description = "Gives the mistakes of one finished test only; no list of it is in the state too_few.",
    params(("id" = String, Path, description = "The id of the test", pattern = "^[0-9a-f]{32}$")),
    responses(
        (status = 200, description = "The report of the test", body = WeakSpotReportResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 404, description = "No such test was finished", body = ErrorResponse),
        (status = 500, description = "The journal cannot be read", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_test_weak_spots(
    State(cases): State<Arc<TypingUseCases>>,
    Path(id): Path<String>,
) -> Result<Json<WeakSpotReportResponse>, ErrorResponse> {
    let unknown = || ErrorResponse::not_found(&"no such test was finished");
    let test = TestIdValueObject::from_text(&id).ok_or_else(unknown)?;
    let report = cases
        .test_reports
        .weak_spots
        .execute(&test)
        .map_err(|error| ErrorResponse::internal(&error))?
        .ok_or_else(unknown)?;
    Ok(Json(WeakSpotReportResponse::from(&report)))
}

#[cfg(test)]
#[path = "show_test_weak_spots_handler_test.rs"]
mod show_test_weak_spots_handler_test;
