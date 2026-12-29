use axum::extract::State;

use super::show_status;
use crate::adapters::primary::serving::http::status_response::StatusResponse;

#[tokio::test]
async fn answers_with_the_status_of_the_program() {
    let status = StatusResponse::of_version("1.2.3");

    let answer = show_status(State(status.clone())).await;

    assert_eq!(answer.0, status);
}
