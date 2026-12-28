use axum::http::StatusCode;
use axum::response::IntoResponse as _;
use http_body_util::BodyExt as _;

use super::ErrorResponse;

#[tokio::test]
async fn an_error_answers_with_its_status_and_a_message_only() {
    let response = ErrorResponse::bad_request(&"seconds is 60 or 120").into_response();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(body.as_ref(), br#"{"message":"seconds is 60 or 120"}"#);
}

#[test]
fn a_failure_of_the_trainer_has_its_own_status() {
    let response = ErrorResponse::internal(&"no random number").into_response();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}
