//! The addresses of the trainer.

use std::sync::Arc;

use axum::Router;
use axum::routing::get;

use super::show_page_handler::show_page;
use super::show_status_handler::show_status;
use super::show_version_handler::show_version;
use super::typing_watch_config::watched;
use crate::core::application::page_source::PageSource;
use crate::core::application::watch_typing_use_case::WatchTypingUseCase;

/// The status, the version, the calls of the other components and the page.
pub(crate) fn routes(
    version: &str,
    typing: WatchTypingUseCase,
    page: PageSource,
    calls: Router,
) -> Router {
    let typing = Arc::new(typing);
    let calls = watched(calls, Arc::clone(&typing));
    let version: Arc<str> = Arc::from(version);
    let status = Router::new()
        .route("/api/status", get(show_status))
        .with_state((Arc::clone(&version), typing));
    let version = Router::new()
        .route("/api/version", get(show_version))
        .with_state(version);
    let page = Router::new().fallback(get(show_page)).with_state(page);
    status.merge(version).merge(calls).merge(page)
}

#[cfg(test)]
#[path = "axum_config_test.rs"]
mod axum_config_test;
