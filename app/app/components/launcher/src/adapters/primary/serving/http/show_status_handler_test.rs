use std::sync::Arc;

use axum::extract::State;
use jiff::Timestamp;

use super::show_status;
use crate::adapters::primary::serving::http::status_response::StatusResponse;
use crate::core::application::clock_service::MockClockService;
use crate::core::application::watch_typing_use_case::WatchTypingUseCase;

#[tokio::test]
async fn answers_with_the_status_of_the_program() {
    let mut clock = MockClockService::new();
    clock.expect_now().return_const(Timestamp::UNIX_EPOCH);
    let typing = Arc::new(WatchTypingUseCase::new(Arc::new(clock)));
    let status = || show_status(State(("1.2.3".into(), Arc::clone(&typing))));

    assert_eq!(status().await.0, StatusResponse::new("1.2.3", false));

    typing.note_change();
    assert_eq!(status().await.0, StatusResponse::new("1.2.3", true));
}
