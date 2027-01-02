//! What the user changes among the choices of the page.

use super::keyboard_enum::KeyboardEnum;
use super::layout::layout_enum::LayoutEnum;
use super::page_settings_value_object::PageSettingsValueObject;

/// The new choices; one that is left out stays as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PageSettingsChangeValueObject {
    pub enter_at_line_end: Option<bool>,
    pub keyboard: Option<KeyboardEnum>,
    pub layout: Option<LayoutEnum>,
    pub keyboard_in_lessons: Option<bool>,
    pub keyboard_in_tests: Option<bool>,
}

impl PageSettingsChangeValueObject {
    /// The kept choices after this change.
    #[must_use]
    pub fn apply_to(self, kept: PageSettingsValueObject) -> PageSettingsValueObject {
        PageSettingsValueObject {
            enter_at_line_end: self.enter_at_line_end.unwrap_or(kept.enter_at_line_end),
            keyboard: self.keyboard.unwrap_or(kept.keyboard),
            layout: self.layout.unwrap_or(kept.layout),
            keyboard_in_lessons: self.keyboard_in_lessons.unwrap_or(kept.keyboard_in_lessons),
            keyboard_in_tests: self.keyboard_in_tests.unwrap_or(kept.keyboard_in_tests),
        }
    }
}

#[cfg(test)]
#[path = "page_settings_change_value_object_test.rs"]
mod page_settings_change_value_object_test;
