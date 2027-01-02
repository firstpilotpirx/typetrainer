//! The kept choices for the page.

use serde::Serialize;
use utoipa::ToSchema;

use super::letter_layout_response::LetterLayoutResponse;
use crate::core::domain::keyboard_enum::KeyboardEnum;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// The shape of the keyboard; a Dactyl is split and named by its rows and columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum KeyboardResponse {
    Standard,
    #[serde(rename = "dactyl_3x5")]
    Dactyl3x5,
    #[serde(rename = "dactyl_3x6")]
    Dactyl3x6,
    #[serde(rename = "dactyl_4x6")]
    Dactyl4x6,
}

impl From<KeyboardEnum> for KeyboardResponse {
    fn from(keyboard: KeyboardEnum) -> Self {
        match keyboard {
            KeyboardEnum::Standard => Self::Standard,
            KeyboardEnum::Dactyl3x5 => Self::Dactyl3x5,
            KeyboardEnum::Dactyl3x6 => Self::Dactyl3x6,
            KeyboardEnum::Dactyl4x6 => Self::Dactyl4x6,
        }
    }
}

/// The places of the letters, as the versions before Dvorak know them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayoutResponse {
    Qwerty,
    Colemak,
    ColemakDh,
}

impl From<LayoutEnum> for LayoutResponse {
    fn from(layout: LayoutEnum) -> Self {
        match layout {
            LayoutEnum::Qwerty | LayoutEnum::Dvorak => Self::Qwerty,
            LayoutEnum::Colemak => Self::Colemak,
            LayoutEnum::ColemakDh => Self::ColemakDh,
        }
    }
}

/// The choices made on the page that outlast a start.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PageSettingsResponse {
    /// Whether a line of the text ends with Enter instead of a space.
    pub(crate) enter_at_line_end: bool,
    pub(crate) keyboard: KeyboardResponse,
    /// The chosen layout; QWERTY when `letter_layout` is given.
    pub(crate) layout: LayoutResponse,
    /// The chosen layout when `layout` has no name for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) letter_layout: Option<LetterLayoutResponse>,
}

impl From<PageSettingsValueObject> for PageSettingsResponse {
    fn from(settings: PageSettingsValueObject) -> Self {
        Self {
            enter_at_line_end: settings.enter_at_line_end,
            keyboard: settings.keyboard.into(),
            layout: settings.layout.into(),
            letter_layout: newer(settings.layout),
        }
    }
}

/// The layout when the older field has no name for it.
fn newer(layout: LayoutEnum) -> Option<LetterLayoutResponse> {
    (layout == LayoutEnum::Dvorak).then(|| layout.into())
}

#[cfg(test)]
#[path = "page_settings_response_test.rs"]
mod page_settings_response_test;
