use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request};
use axum::routing::get;
use jiff::Timestamp;
use tower::ServiceExt as _;

use super::watched;
use crate::core::application::clock_service::MockClockService;
use crate::core::application::watch_typing_use_case::WatchTypingUseCase;

async fn typing_after(method: Method) -> bool {
    let mut clock = MockClockService::new();
    clock.expect_now().return_const(Timestamp::UNIX_EPOCH);
    let typing = Arc::new(WatchTypingUseCase::new(Arc::new(clock)));
    let keys = get(|| async { "keys" }).post(|| async { "kept" });
    let calls = watched(Router::new().route("/api/keys", keys), Arc::clone(&typing));
    let request = Request::builder().method(method).uri("/api/keys");
    let answer = calls.oneshot(request.body(Body::empty()).unwrap()).await;
    assert!(answer.unwrap().status().is_success());
    typing.is_typing()
}

#[tokio::test]
async fn a_changing_call_is_typing_and_a_reading_one_is_not() {
    assert!(typing_after(Method::POST).await);
    assert!(!typing_after(Method::GET).await);
}
