//! The next line the page gets.

use serde::Serialize;
use utoipa::ToSchema;

use super::ladder_line_response::LadderLineResponse;
use crate::core::domain::ladder::added_line_value_object::AddedLineValueObject;

/// The next line of a practice.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct AddLineResponse {
    pub(crate) line: LadderLineResponse,
    /// The share of right letters in the last finished line, in thousandths of a percent; left out
    /// while no line is finished.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false, minimum = 0, maximum = 100_000)]
    pub(crate) last_right: Option<u32>,
    /// True when the lesson is over; then `line` is the last one the page has.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) done: Option<bool>,
}

impl From<&AddedLineValueObject> for AddLineResponse {
    fn from(added: &AddedLineValueObject) -> Self {
        Self {
            line: LadderLineResponse::from(&added.line),
            last_right: added.last_right,
            done: added.done.then_some(true),
        }
    }
}

#[cfg(test)]
#[path = "add_line_response_test.rs"]
mod add_line_response_test;
