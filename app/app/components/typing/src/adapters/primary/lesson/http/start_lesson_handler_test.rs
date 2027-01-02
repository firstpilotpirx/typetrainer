use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse as _;

use super::start_lesson;
use crate::lib_test::use_cases;

async fn start(wish: &str) -> StatusCode {
    let request = serde_json::from_str(&format!(r#"{{"what":"letters",{wish}}}"#)).unwrap();
    let answer = start_lesson(State(use_cases()), Ok(Json(request))).await;
    answer.into_response().status()
}

#[tokio::test]
async fn only_what_the_words_hold_gives_a_lesson() {
    assert_eq!(start(r#""items":["h"]"#).await, StatusCode::OK);
    assert_eq!(start(r#""mix":"all""#).await, StatusCode::OK);
    assert_eq!(start(r#""items":["q"]"#).await, StatusCode::BAD_REQUEST);
    assert_eq!(start(r#""mix":"row""#).await, StatusCode::BAD_REQUEST);
}
