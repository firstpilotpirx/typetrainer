use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse as _;

use super::start_mistake_practice;
use crate::lib_test::use_cases;

async fn start(wish: &str) -> StatusCode {
    let request = serde_json::from_str(&format!(r#"{{"seconds":300,{wish}}}"#)).unwrap();
    let answer = start_mistake_practice(State(use_cases()), Ok(Json(request))).await;
    answer.into_response().status()
}

#[tokio::test]
async fn only_mistakes_that_can_be_trained_give_practice() {
    let spot = |name: &str| format!(r#""spots":[{{"what":"letters","name":"{name}"}}]"#);

    assert_eq!(start(&spot("h")).await, StatusCode::OK);
    assert_eq!(start(&spot("q")).await, StatusCode::BAD_REQUEST);
    assert_eq!(start(r#""of":"all""#).await, StatusCode::BAD_REQUEST);
}
