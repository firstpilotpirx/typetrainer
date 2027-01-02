//! Which keyboard the user types on.

/// The shape of the keyboard in the picture; the Dactyls are split and named by rows and columns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum KeyboardEnum {
    #[default]
    Standard,
    Dactyl3x5,
    Dactyl3x6,
    Dactyl4x6,
    Totem,
    Corne3x5,
    Corne3x6,
    FerrisSweep,
    Lily58,
    Sofle,
    Kyria,
    Ergodox,
    Moonlander,
    Planck,
}

impl KeyboardEnum {
    pub(crate) const ALL: [Self; 14] = [
        Self::Standard,
        Self::Dactyl3x5,
        Self::Dactyl3x6,
        Self::Dactyl4x6,
        Self::Totem,
        Self::Corne3x5,
        Self::Corne3x6,
        Self::FerrisSweep,
        Self::Lily58,
        Self::Sofle,
        Self::Kyria,
        Self::Ergodox,
        Self::Moonlander,
        Self::Planck,
    ];

    /// How the kept choices name the keyboard.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Dactyl3x5 => "dactyl_3x5",
            Self::Dactyl3x6 => "dactyl_3x6",
            Self::Dactyl4x6 => "dactyl_4x6",
            Self::Totem => "totem",
            Self::Corne3x5 => "corne_3x5",
            Self::Corne3x6 => "corne_3x6",
            Self::FerrisSweep => "ferris_sweep",
            Self::Lily58 => "lily58",
            Self::Sofle => "sofle",
            Self::Kyria => "kyria",
            Self::Ergodox => "ergodox",
            Self::Moonlander => "moonlander",
            Self::Planck => "planck",
        }
    }
}

#[cfg(test)]
#[path = "keyboard_enum_test.rs"]
mod keyboard_enum_test;
