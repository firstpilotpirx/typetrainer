use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse as _;
use http_body_util::BodyExt as _;

use super::start_timed_test;
use crate::adapters::primary::typingtest::http::start_timed_test_request::StartTimedTestRequest;
use crate::lib_test::use_cases;

#[tokio::test]
async fn an_own_length_gives_a_test() {
    let request = StartTimedTestRequest { seconds: 90 };

    let Json(answer) = start_timed_test(State(use_cases()), Ok(Json(request)))
        .await
        .unwrap();

    assert_eq!(answer.seconds, 90);
}

#[tokio::test]
async fn a_refused_length_names_the_allowed_ones() {
    let request = StartTimedTestRequest { seconds: 9 };

    let refused = start_timed_test(State(use_cases()), Ok(Json(request)))
        .await
        .unwrap_err()
        .into_response();

    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    let body = refused.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(
        body.as_ref(),
        br#"{"message":"seconds is a whole number from 10 to 300"}"#
    );
}
