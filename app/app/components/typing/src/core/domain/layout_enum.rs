//! Where the letters are on the keyboard of the user.

/// The layout of the letters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LayoutEnum {
    #[default]
    Qwerty,
    Colemak,
    ColemakDh,
}

#[cfg(test)]
#[path = "layout_enum_test.rs"]
mod layout_enum_test;
