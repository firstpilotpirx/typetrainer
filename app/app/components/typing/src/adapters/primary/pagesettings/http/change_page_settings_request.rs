//! What the page sends to keep a choice.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// The choices to keep.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChangePageSettingsRequest {
    /// Whether a line of the text ends with Enter instead of a space.
    pub(crate) enter_at_line_end: bool,
}

impl From<ChangePageSettingsRequest> for PageSettingsValueObject {
    fn from(request: ChangePageSettingsRequest) -> Self {
        Self {
            enter_at_line_end: request.enter_at_line_end,
        }
    }
}

#[cfg(test)]
#[path = "change_page_settings_request_test.rs"]
mod change_page_settings_request_test;
