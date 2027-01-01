//! A test typed up to its end.

#[path = "typed_test.rs"]
pub(crate) mod typed_test;

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};

use typed_test::{first_keys, send};

/// What a call about the test answers before its end, and the results of the end.
pub(crate) async fn until_the_end(router: &Router, call: &str) -> (StatusCode, Value) {
    send(router, "keys", first_keys(&[0, 1])).await;
    let (before, _) = send(router, call, Value::Null).await;
    let end = json!({ "ended": "time", "elapsed_ms": 60_000 });
    let (_, results) = send(router, "finish", end).await;
    (before, results)
}
