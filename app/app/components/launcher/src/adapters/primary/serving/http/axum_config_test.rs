use std::borrow::Cow;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use tower::ServiceExt as _;

use super::routes;

async fn status(address: &str) -> StatusCode {
    let calls = Router::new().route("/api/other", get(|| async { "other" }));
    let routes = routes("1.2.3", |_| Some(Cow::Borrowed(b"page")), calls);
    let request = Request::get(address).body(Body::empty()).unwrap();
    routes.oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn serves_the_status_the_calls_and_the_page() {
    for address in ["/api/status", "/api/other", "/", "/assets/a.js"] {
        assert_eq!(status(address).await, StatusCode::OK, "{address}");
    }
    assert_eq!(status("/api/none").await, StatusCode::NOT_FOUND);
}
