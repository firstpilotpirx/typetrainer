use axum::Json;
use axum::extract::State;

use super::start_test;
use crate::adapters::primary::typingtest::http::axum_config::use_cases_fixture_test::use_cases;
use crate::adapters::primary::typingtest::http::start_test_request::StartTestRequest;

#[tokio::test]
async fn a_known_length_gives_a_test() {
    let request = StartTestRequest { seconds: 120 };

    let Json(answer) = start_test(State(use_cases()), Ok(Json(request)))
        .await
        .unwrap();

    assert_eq!(answer.seconds, 120);
}

#[tokio::test]
async fn another_length_gives_none() {
    let request = StartTestRequest { seconds: 30 };

    let answer = start_test(State(use_cases()), Ok(Json(request))).await;

    assert!(answer.is_err());
}
