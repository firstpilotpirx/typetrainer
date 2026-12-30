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

impl KeyboardEnum {
    pub(crate) const ALL: [Self; 4] = [
        Self::Standard,
        Self::Dactyl3x5,
        Self::Dactyl3x6,
        Self::Dactyl4x6,
    ];

    /// How the kept choices name the keyboard.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Dactyl3x5 => "dactyl_3x5",
            Self::Dactyl3x6 => "dactyl_3x6",
            Self::Dactyl4x6 => "dactyl_4x6",
        }
    }
}

#[cfg(test)]
#[path = "keyboard_enum_test.rs"]
mod keyboard_enum_test;
