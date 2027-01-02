//! What the page sends to keep a choice.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::keyboard_enum::KeyboardEnum;
use crate::core::domain::layout_enum::LayoutEnum;
use crate::core::domain::page_settings_change_value_object::PageSettingsChangeValueObject;

/// The shape of the keyboard; a Dactyl is split and named by its rows and columns.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum KeyboardRequest {
    Standard,
    #[serde(rename = "dactyl_3x5")]
    Dactyl3x5,
    #[serde(rename = "dactyl_3x6")]
    Dactyl3x6,
    #[serde(rename = "dactyl_4x6")]
    Dactyl4x6,
}

impl From<KeyboardRequest> for KeyboardEnum {
    fn from(keyboard: KeyboardRequest) -> Self {
        match keyboard {
            KeyboardRequest::Standard => Self::Standard,
            KeyboardRequest::Dactyl3x5 => Self::Dactyl3x5,
            KeyboardRequest::Dactyl3x6 => Self::Dactyl3x6,
            KeyboardRequest::Dactyl4x6 => Self::Dactyl4x6,
        }
    }
}

/// The places of the letters.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayoutRequest {
    Qwerty,
    Colemak,
    ColemakDh,
    Dvorak,
}

impl From<LayoutRequest> for LayoutEnum {
    fn from(layout: LayoutRequest) -> Self {
        match layout {
            LayoutRequest::Qwerty => Self::Qwerty,
            LayoutRequest::Colemak => Self::Colemak,
            LayoutRequest::ColemakDh => Self::ColemakDh,
            LayoutRequest::Dvorak => Self::Dvorak,
        }
    }
}

/// The choices to keep; one that is left out stays as it is.
#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChangePageSettingsRequest {
    /// Whether a line of the text ends with Enter instead of a space.
    #[schema(nullable = false)]
    pub(crate) enter_at_line_end: Option<bool>,
    #[schema(nullable = false)]
    pub(crate) keyboard: Option<KeyboardRequest>,
    #[schema(nullable = false)]
    pub(crate) layout: Option<LayoutRequest>,
}

impl From<ChangePageSettingsRequest> for PageSettingsChangeValueObject {
    fn from(request: ChangePageSettingsRequest) -> Self {
        Self {
            enter_at_line_end: request.enter_at_line_end,
            keyboard: request.keyboard.map(KeyboardEnum::from),
            layout: request.layout.map(LayoutEnum::from),
        }
    }
}

#[cfg(test)]
#[path = "change_page_settings_request_test.rs"]
mod change_page_settings_request_test;
