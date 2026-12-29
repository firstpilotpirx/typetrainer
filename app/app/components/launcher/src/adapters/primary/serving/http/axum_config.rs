//! The addresses of the trainer.

use axum::Router;
use axum::routing::get;

use super::show_page_handler::show_page;
use super::show_status_handler::show_status;
use super::status_response::StatusResponse;
use crate::core::application::page_source::PageSource;

/// The status, the calls of the other components and the page.
pub(crate) fn routes(version: &str, page: PageSource, calls: Router) -> Router {
    let status = Router::new()
        .route("/api/status", get(show_status))
        .with_state(StatusResponse::of_version(version));
    let page = Router::new().fallback(get(show_page)).with_state(page);
    status.merge(calls).merge(page)
}

#[cfg(test)]
#[path = "axum_config_test.rs"]
mod axum_config_test;
