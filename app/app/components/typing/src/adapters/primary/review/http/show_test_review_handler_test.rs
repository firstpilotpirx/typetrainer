use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse as _;

use super::show_test_review;
use crate::lib_test::use_cases;

#[tokio::test]
async fn a_test_nobody_finished_has_no_review() {
    for id in ["1".to_owned(), "0".repeat(32)] {
        let answer = show_test_review(State(use_cases()), Path(id)).await;

        let status = answer.unwrap_err().into_response().status();
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}
