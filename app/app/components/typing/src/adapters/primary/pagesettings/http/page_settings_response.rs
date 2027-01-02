//! The kept choices for the page.

use serde::Serialize;
use utoipa::ToSchema;

use super::keyboard_shape_response::KeyboardShapeResponse;
use super::letter_layout_response::LetterLayoutResponse;
use crate::core::domain::keyboard_enum::KeyboardEnum;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// The shape of the keyboard, as the versions before the Totem know them.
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
    /// The chosen keyboard; the standard one when `keyboard_shape` is given.
    pub(crate) keyboard: KeyboardResponse,
    /// The chosen keyboard when `keyboard` has no name for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) keyboard_shape: Option<KeyboardShapeResponse>,
    /// The chosen layout; QWERTY when `letter_layout` is given.
    pub(crate) layout: LayoutResponse,
    /// The chosen layout when `layout` has no name for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) letter_layout: Option<LetterLayoutResponse>,
    /// Whether the keyboard is shown below the text in lessons and Repeat.
    pub(crate) keyboard_in_lessons: bool,
    /// Whether the keyboard is shown below the text in tests.
    pub(crate) keyboard_in_tests: bool,
}

impl From<PageSettingsValueObject> for PageSettingsResponse {
    fn from(settings: PageSettingsValueObject) -> Self {
        let (keyboard, keyboard_shape) = told(settings.keyboard);
        Self {
            enter_at_line_end: settings.enter_at_line_end,
            keyboard,
            keyboard_shape,
            layout: settings.layout.into(),
            letter_layout: newer(settings.layout),
            keyboard_in_lessons: settings.keyboard_in_lessons,
            keyboard_in_tests: settings.keyboard_in_tests,
        }
    }
}

/// The keyboard in the older field, and beside it when that field has no name for it.
fn told(keyboard: KeyboardEnum) -> (KeyboardResponse, Option<KeyboardShapeResponse>) {
    match keyboard {
        KeyboardEnum::Standard => (KeyboardResponse::Standard, None),
        KeyboardEnum::Dactyl3x5 => (KeyboardResponse::Dactyl3x5, None),
        KeyboardEnum::Dactyl3x6 => (KeyboardResponse::Dactyl3x6, None),
        KeyboardEnum::Dactyl4x6 => (KeyboardResponse::Dactyl4x6, None),
        KeyboardEnum::Totem
        | KeyboardEnum::Corne3x5
        | KeyboardEnum::Corne3x6
        | KeyboardEnum::FerrisSweep
        | KeyboardEnum::Lily58
        | KeyboardEnum::Sofle
        | KeyboardEnum::Kyria
        | KeyboardEnum::Ergodox
        | KeyboardEnum::Moonlander
        | KeyboardEnum::Planck => (KeyboardResponse::Standard, Some(keyboard.into())),
    }
}

/// The layout when the older field has no name for it.
fn newer(layout: LayoutEnum) -> Option<LetterLayoutResponse> {
    (layout == LayoutEnum::Dvorak).then(|| layout.into())
}

#[cfg(test)]
#[path = "page_settings_response_test.rs"]
mod page_settings_response_test;
