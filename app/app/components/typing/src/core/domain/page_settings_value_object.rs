//! What the user chose on the page for all later tests.

use super::keyboard_enum::KeyboardEnum;
use super::layout::layout_enum::LayoutEnum;

/// The choices that outlast a start of the trainer; without any choice each has its normal value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PageSettingsValueObject {
    /// Whether a line of the text ends with Enter instead of a space.
    pub enter_at_line_end: bool,
    /// The keyboard the letters are shown on.
    pub keyboard: KeyboardEnum,
    /// The places of the letters on it.
    pub layout: LayoutEnum,
    /// Whether the keyboard is shown below the text in lessons and Repeat.
    pub keyboard_in_lessons: bool,
    /// Whether the keyboard is shown below the text in tests.
    pub keyboard_in_tests: bool,
}

#[cfg(test)]
#[path = "page_settings_value_object_test.rs"]
mod page_settings_value_object_test;
