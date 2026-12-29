use axum::http::StatusCode;
use axum::response::IntoResponse as _;
use http_body_util::BodyExt as _;

use super::{ErrorResponse, StartTestError};
use crate::core::application::random_error::RandomError;
use crate::core::domain::practice::practice_error::PracticeError;

#[tokio::test]
async fn an_error_answers_with_its_status_and_a_message_only() {
    let response = ErrorResponse::bad_request(&"seconds is wrong").into_response();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(body.as_ref(), br#"{"message":"seconds is wrong"}"#);
}

#[test]
fn every_kind_of_failure_has_its_own_status() {
    let failure = ErrorResponse::internal(&"no random number").into_response();
    let missing = ErrorResponse::not_found(&"no such test").into_response();

    assert_eq!(failure.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_wrong_practice_is_the_fault_of_the_caller_and_missing_numbers_are_not() {
    let status =
        |error: StartTestError| ErrorResponse::no_new_test(&error).into_response().status();
    let random = RandomError {
        reason: "none".to_owned(),
    };

    assert_eq!(
        status(PracticeError::NoWord.into()),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(status(random.into()), StatusCode::INTERNAL_SERVER_ERROR);
}
