use axum::Json;
use axum::extract::State;

use super::start_test;
use crate::adapters::primary::typingtest::http::start_test_request::StartTestRequest;
use crate::lib_test::use_cases;

async fn answered(seconds: u16) -> Option<u16> {
    let wish = Ok(Json(StartTestRequest { seconds }));
    let answer = start_test(State(use_cases()), wish).await.ok()?;
    Some(answer.0.seconds)
}

#[tokio::test]
async fn only_the_lengths_of_version_0_1_are_taken() {
    assert_eq!(answered(60).await, Some(60));
    assert_eq!(answered(120).await, Some(120));
    assert_eq!(answered(90).await, None);
}
