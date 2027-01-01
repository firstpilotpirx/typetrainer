//! `GET /api/tests/{id}/review`: what was typed in a finished test.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};

use super::test_review_response::TestReviewResponse;
use crate::adapters::primary::statistics::http::show_statistics_handler::in_background;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// Answers with the typed text, its marks and the mistakes.
#[utoipa::path(
    get,
    path = "/api/tests/{id}/review",
    operation_id = "showTestReview",
    tag = "tests",
    summary = "Show what was typed in a test",
    description = "Gives the typed text of a finished test or practice with every place marked, its mistakes in the order typed and the numbers of correction.",
    params(("id" = String, Path, description = "The id of the test", pattern = "^[0-9a-f]{32}$")),
    responses(
        (status = 200, description = "The review", body = TestReviewResponse),
        (status = 404, description = "No such test was finished", body = ErrorResponse),
        ErrorResponse,
    ),
)]
pub(crate) async fn show_test_review(
    State(cases): State<Arc<TypingUseCases>>,
    Path(id): Path<String>,
) -> Result<Json<TestReviewResponse>, ErrorResponse> {
    let test = finished_test(&id)?;
    let review = in_background(move || cases.test_reports.review.execute(&test));
    review
        .await?
        .map(|test| Json(test.into()))
        .ok_or_else(ErrorResponse::no_finished_test)
}

/// The test an address names; text that is no id names none.
pub(crate) fn finished_test(id: &str) -> Result<TestIdValueObject, ErrorResponse> {
    TestIdValueObject::from_text(id).ok_or_else(ErrorResponse::no_finished_test)
}

#[cfg(test)]
#[path = "show_test_review_handler_test.rs"]
mod show_test_review_handler_test;
