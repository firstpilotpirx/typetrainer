//! What the page sends to get the next line.

use serde::Deserialize;
use utoipa::ToSchema;

/// The question for the line after those the page holds.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct AddLineRequest {
    /// How many lines the page holds. The same number gives the same line.
    pub(crate) have: usize,
}

#[cfg(test)]
#[path = "add_line_request_test.rs"]
mod add_line_request_test;
