//! What the page sends to keep a choice.

use serde::Deserialize;
use utoipa::ToSchema;

use super::layout_request::LayoutRequest;
use crate::core::domain::keyboard_enum::KeyboardEnum;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::page_settings_change_value_object::PageSettingsChangeValueObject;

/// The shape of the keyboard; a Dactyl and a Corne are split and named by their rows and columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum KeyboardRequest {
    Standard,
    #[serde(rename = "dactyl_3x5")]
    Dactyl3x5,
    #[serde(rename = "dactyl_3x6")]
    Dactyl3x6,
    #[serde(rename = "dactyl_4x6")]
    Dactyl4x6,
    Totem,
    #[serde(rename = "corne_3x5")]
    Corne3x5,
    #[serde(rename = "corne_3x6")]
    Corne3x6,
    FerrisSweep,
    Lily58,
    Sofle,
    Kyria,
    Ergodox,
    Moonlander,
    Planck,
}

/// The keyboard of the trainer for each one the page asks for.
const KEYBOARDS: [(KeyboardRequest, KeyboardEnum); 14] = [
    (KeyboardRequest::Standard, KeyboardEnum::Standard),
    (KeyboardRequest::Dactyl3x5, KeyboardEnum::Dactyl3x5),
    (KeyboardRequest::Dactyl3x6, KeyboardEnum::Dactyl3x6),
    (KeyboardRequest::Dactyl4x6, KeyboardEnum::Dactyl4x6),
    (KeyboardRequest::Totem, KeyboardEnum::Totem),
    (KeyboardRequest::Corne3x5, KeyboardEnum::Corne3x5),
    (KeyboardRequest::Corne3x6, KeyboardEnum::Corne3x6),
    (KeyboardRequest::FerrisSweep, KeyboardEnum::FerrisSweep),
    (KeyboardRequest::Lily58, KeyboardEnum::Lily58),
    (KeyboardRequest::Sofle, KeyboardEnum::Sofle),
    (KeyboardRequest::Kyria, KeyboardEnum::Kyria),
    (KeyboardRequest::Ergodox, KeyboardEnum::Ergodox),
    (KeyboardRequest::Moonlander, KeyboardEnum::Moonlander),
    (KeyboardRequest::Planck, KeyboardEnum::Planck),
];

impl From<KeyboardRequest> for KeyboardEnum {
    fn from(keyboard: KeyboardRequest) -> Self {
        let known = KEYBOARDS.iter().find(|(asked, _)| *asked == keyboard);
        known.map(|(_, known)| *known).unwrap_or_default()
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
    /// Whether the keyboard is shown below the text in lessons and Repeat.
    #[schema(nullable = false)]
    pub(crate) keyboard_in_lessons: Option<bool>,
    /// Whether the keyboard is shown below the text in tests.
    #[schema(nullable = false)]
    pub(crate) keyboard_in_tests: Option<bool>,
}

impl From<ChangePageSettingsRequest> for PageSettingsChangeValueObject {
    fn from(request: ChangePageSettingsRequest) -> Self {
        Self {
            enter_at_line_end: request.enter_at_line_end,
            keyboard: request.keyboard.map(KeyboardEnum::from),
            layout: request.layout.map(LayoutEnum::from),
            keyboard_in_lessons: request.keyboard_in_lessons,
            keyboard_in_tests: request.keyboard_in_tests,
        }
    }
}

#[cfg(test)]
#[path = "change_page_settings_request_test.rs"]
mod change_page_settings_request_test;
