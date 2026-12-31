use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse as _;

use super::{AddLineError, AddLineRequest, add_line, refusal};
use crate::core::application::random_error::RandomError;
use crate::lib_test::use_cases;

#[tokio::test]
async fn a_test_nobody_types_has_no_next_line() {
    for id in ["1".to_owned(), "0".repeat(32)] {
        let request = Ok(Json(AddLineRequest { have: 3 }));
        let answer = add_line(State(use_cases()), Path(id), request).await;

        assert_eq!(answer.into_response().status(), StatusCode::NOT_FOUND);
    }
}

#[test]
fn a_wrong_question_is_the_fault_of_the_caller_and_missing_numbers_are_not() {
    let status = |error: AddLineError| refusal(&error).into_response().status();
    let random = RandomError {
        reason: "none".to_owned(),
    };

    assert_eq!(status(AddLineError::NoSteps), StatusCode::BAD_REQUEST);
    let too_many = AddLineError::TooMany { lines: 3 };
    assert_eq!(status(too_many), StatusCode::BAD_REQUEST);
    assert_eq!(status(random.into()), StatusCode::INTERNAL_SERVER_ERROR);
}
