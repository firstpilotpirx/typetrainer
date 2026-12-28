//! Every address that is no call: the page and its files.

use axum::extract::State;
use axum::http::{Uri, header};
use axum::response::{IntoResponse as _, Response};

use super::content_type_mapper::content_type;
use super::error_response::ErrorResponse;
use crate::core::application::page_source::PageSource;

const START_FILE: &str = "index.html";
/// Where the calls are; an unknown one is no file of the page.
pub(crate) const CALLS: &str = "/api";

/// Answers with a file of the page.
pub(crate) async fn show_page(State(page): State<PageSource>, address: Uri) -> Response {
    let path = address.path();
    if path.starts_with(CALLS) {
        return ErrorResponse::not_found("there is no such call").into_response();
    }
    let file = match path.trim_start_matches('/') {
        "" => START_FILE,
        file => file,
    };
    page(file).map_or_else(
        || ErrorResponse::not_found("there is no such page").into_response(),
        |bytes| ([(header::CONTENT_TYPE, content_type(file))], bytes).into_response(),
    )
}

#[cfg(test)]
#[path = "show_page_handler_test.rs"]
mod show_page_handler_test;
