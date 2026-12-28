//! Steps of the `trainer-server` capability.

use std::borrow::Cow;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::routing::post;
use cucumber::{given, then, when};
use launcher::LauncherConfig;
use tower::ServiceExt as _;

use crate::LauncherWorld;

#[given("the trainer is running")]
fn running(world: &mut LauncherWorld) {
    let calls = Router::new().route("/api/tests", post(|| async { "a new test" }));
    let page = |_: &str| Some(Cow::Borrowed(b"page".as_slice()));
    world.trainer = Some(LauncherConfig::trainer("1.2.3", page, calls));
}

#[when("a page of another site sends a request to the trainer under a foreign host name")]
async fn foreign_request(world: &mut LauncherWorld) {
    let trainer = world.trainer.clone().unwrap();
    for request in [Request::get("/"), Request::post("/api/tests")] {
        let request = request
            .header(header::HOST, "trainer.example:4747")
            .body(Body::empty())
            .unwrap();
        let answer = trainer.clone().oneshot(request).await.unwrap();
        world.answers.push(answer.status());
    }
}

#[then("the trainer refuses the request")]
fn refused(world: &mut LauncherWorld) {
    assert_eq!(world.answers, [StatusCode::FORBIDDEN; 2]);
}
