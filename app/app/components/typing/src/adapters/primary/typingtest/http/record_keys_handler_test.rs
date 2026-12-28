use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse as _;

use super::record_keys;
use crate::adapters::primary::typingtest::http::axum_config::use_cases_fixture_test::use_cases;
use crate::adapters::primary::typingtest::http::record_keys_request::RecordKeysRequest;

async fn send(id: &str) -> StatusCode {
    let request = RecordKeysRequest {
        start: None,
        keys: Vec::new(),
    };
    record_keys(State(use_cases()), Path(id.to_owned()), Ok(Json(request)))
        .await
        .unwrap_or_else(|error| error.into_response().status())
}

#[tokio::test]
async fn a_batch_needs_the_id_of_a_test() {
    assert_eq!(send(&"0".repeat(32)).await, StatusCode::NO_CONTENT);
    assert_eq!(send("1").await, StatusCode::BAD_REQUEST);
}
