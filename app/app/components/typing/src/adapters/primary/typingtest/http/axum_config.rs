//! The addresses of the calls.

use std::sync::Arc;

use axum::Router;
use axum::routing::post;

use super::start_test_handler::start_test;
use crate::core::application::start_test_use_case::StartTestUseCase;

/// Every call about typing tests.
pub(crate) fn routes(start: Arc<StartTestUseCase>) -> Router {
    Router::new()
        .route("/api/tests", post(start_test))
        .with_state(start)
}

#[cfg(test)]
#[path = "axum_config_test.rs"]
mod axum_config_test;
