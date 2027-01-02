//! The clock of the computer through the running component.

#![forbid(unsafe_code)]

use std::borrow::Cow;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use axum::routing::post;
use http_body_util::BodyExt as _;
use launcher::LauncherConfig;
use tower::ServiceExt as _;

#[tokio::test]
async fn a_change_of_this_moment_is_typing() {
    let calls = Router::new().route("/api/tests", post(|| async { "a new test" }));
    let page = |_: &str| Some(Cow::Borrowed(b"page".as_slice()));
    let trainer = LauncherConfig::trainer("1.2.3", page, calls);
    let mut answers = Vec::new();

    for request in [
        Request::get("/api/status"),
        Request::post("/api/tests"),
        Request::get("/api/status"),
    ] {
        let request = request.header(header::HOST, "127.0.0.1:4747");
        let request = request.body(Body::empty()).unwrap();
        let answer = trainer.clone().oneshot(request).await.unwrap();
        let body = answer.into_body().collect().await.unwrap().to_bytes();
        answers.push(String::from_utf8(body.to_vec()).unwrap());
    }

    assert!(answers[0].contains(r#""typing":false"#), "{}", answers[0]);
    assert!(answers[2].contains(r#""typing":true"#), "{}", answers[2]);
}
