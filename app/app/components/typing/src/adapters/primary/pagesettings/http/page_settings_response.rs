//! The kept choices for the page.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// The choices made on the page that outlast a start.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PageSettingsResponse {
    /// Whether a line of the text ends with Enter instead of a space.
    pub(crate) enter_at_line_end: bool,
}

impl From<PageSettingsValueObject> for PageSettingsResponse {
    fn from(settings: PageSettingsValueObject) -> Self {
        Self {
            enter_at_line_end: settings.enter_at_line_end,
        }
    }
}

#[cfg(test)]
#[path = "page_settings_response_test.rs"]
mod page_settings_response_test;
