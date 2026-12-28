use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt as _;

use super::routes;
use super::use_cases_fixture_test::use_cases;

#[tokio::test]
async fn every_call_has_one_method() {
    let router = routes(use_cases());

    for path in ["", "/1/keys", "/1/finish", "/1/results"] {
        let request = Request::delete(format!("/api/tests{path}"))
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED, "{path}");
    }
}
