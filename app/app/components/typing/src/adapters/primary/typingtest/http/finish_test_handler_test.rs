use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse as _;

use super::finish_test;
use crate::adapters::primary::typingtest::http::axum_config::use_cases_fixture_test::use_cases;
use crate::adapters::primary::typingtest::http::finish_test_request::{
    FinishTestRequest, TestEndRequest,
};

#[tokio::test]
async fn a_test_nobody_typed_cannot_end() {
    for id in ["1".to_owned(), "0".repeat(32)] {
        let request = FinishTestRequest {
            ended: TestEndRequest::Time,
            elapsed_ms: 60_000,
        };
        let answer = finish_test(State(use_cases()), Path(id), Ok(Json(request))).await;

        let status = answer.unwrap_err().into_response().status();
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}
