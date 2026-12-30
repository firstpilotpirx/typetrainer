//! Which keyboard the user types on.

/// The shape of the keyboard in the picture; the Dactyls are split and named by rows and columns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum KeyboardEnum {
    #[default]
    Standard,
    Dactyl3x5,
    Dactyl3x6,
    Dactyl4x6,
}

#[cfg(test)]
#[path = "keyboard_enum_test.rs"]
mod keyboard_enum_test;
