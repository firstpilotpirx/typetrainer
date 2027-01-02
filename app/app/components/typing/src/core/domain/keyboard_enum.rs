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

const NORMAL: &str = "standard";

/// The names in the kept choices.
const NAMES: [(KeyboardEnum, &str); 14] = [
    (KeyboardEnum::Standard, NORMAL),
    (KeyboardEnum::Dactyl3x5, "dactyl_3x5"),
    (KeyboardEnum::Dactyl3x6, "dactyl_3x6"),
    (KeyboardEnum::Dactyl4x6, "dactyl_4x6"),
    (KeyboardEnum::Totem, "totem"),
    (KeyboardEnum::Corne3x5, "corne_3x5"),
    (KeyboardEnum::Corne3x6, "corne_3x6"),
    (KeyboardEnum::FerrisSweep, "ferris_sweep"),
    (KeyboardEnum::Lily58, "lily58"),
    (KeyboardEnum::Sofle, "sofle"),
    (KeyboardEnum::Kyria, "kyria"),
    (KeyboardEnum::Ergodox, "ergodox"),
    (KeyboardEnum::Moonlander, "moonlander"),
    (KeyboardEnum::Planck, "planck"),
];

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
        let named = NAMES.iter().find(|(keyboard, _)| *keyboard == self);
        named.map_or(NORMAL, |(_, name)| name)
    }
}

#[cfg(test)]
#[path = "keyboard_enum_test.rs"]
mod keyboard_enum_test;
