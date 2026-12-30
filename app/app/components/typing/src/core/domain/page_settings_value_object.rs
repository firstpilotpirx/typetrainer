//! What the user chose on the page for all later tests.

/// The choices that outlast a start of the trainer; without any choice each of them is off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PageSettingsValueObject {
    /// Whether a line of the text ends with Enter instead of a space.
    pub enter_at_line_end: bool,
}

#[cfg(test)]
#[path = "page_settings_value_object_test.rs"]
mod page_settings_value_object_test;
