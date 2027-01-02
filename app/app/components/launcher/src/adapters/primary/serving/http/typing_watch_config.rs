//! Notes the changes the page sends.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;

use crate::core::application::watch_typing_use_case::WatchTypingUseCase;

/// The calls, each change among them noted.
pub(crate) fn watched(calls: Router, typing: Arc<WatchTypingUseCase>) -> Router {
    calls.layer(from_fn_with_state(typing, note))
}

async fn note(
    State(typing): State<Arc<WatchTypingUseCase>>,
    request: Request,
    next: Next,
) -> Response {
    if request.method() == Method::POST {
        typing.note_change();
    }
    next.run(request).await
}

#[cfg(test)]
#[path = "typing_watch_config_test.rs"]
mod typing_watch_config_test;
