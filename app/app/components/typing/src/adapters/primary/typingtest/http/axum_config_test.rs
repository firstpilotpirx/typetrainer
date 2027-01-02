use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt as _;

use super::routes;
use crate::lib_test::use_cases;

#[tokio::test]
async fn every_call_takes_only_its_methods() {
    let router = routes(use_cases());

    for path in [
        "lessons",
        "mistake-practice",
        "page-settings",
        "practice",
        "practice/mistakes",
        "statistics",
        "statistics/spot",
        "statistics/tests",
        "statistics/weak",
        "statistics/weak/spot",
        "tests",
        "timed-tests",
        "tests/1/keys",
        "tests/1/finish",
        "tests/1/lines",
        "tests/1/results",
        "tests/1/review",
        "tests/1/weak-spots",
        "weak-spots",
    ] {
        let request = Request::delete(format!("/api/{path}"))
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED, "{path}");
    }
}
