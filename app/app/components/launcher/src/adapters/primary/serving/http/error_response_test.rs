use axum::http::StatusCode;
use axum::response::IntoResponse as _;
use http_body_util::BodyExt as _;

use super::ErrorResponse;

#[tokio::test]
async fn answers_with_the_status_and_the_reason() {
    for (answer, status) in [
        (ErrorResponse::forbidden("no"), StatusCode::FORBIDDEN),
        (ErrorResponse::not_found("no"), StatusCode::NOT_FOUND),
    ] {
        let response = answer.into_response();
        assert_eq!(response.status(), status);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body, r#"{"message":"no"}"#);
    }
}
