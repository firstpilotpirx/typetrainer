//! The shape of the keyboard, every one the trainer knows.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::keyboard_enum::KeyboardEnum;

/// The shape of the keyboard; a Dactyl and a Corne are split and named by their rows and columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum KeyboardShapeResponse {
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

impl From<KeyboardEnum> for KeyboardShapeResponse {
    fn from(keyboard: KeyboardEnum) -> Self {
        match keyboard {
            KeyboardEnum::Standard => Self::Standard,
            KeyboardEnum::Dactyl3x5 => Self::Dactyl3x5,
            KeyboardEnum::Dactyl3x6 => Self::Dactyl3x6,
            KeyboardEnum::Dactyl4x6 => Self::Dactyl4x6,
            KeyboardEnum::Totem => Self::Totem,
            KeyboardEnum::Corne3x5 => Self::Corne3x5,
            KeyboardEnum::Corne3x6 => Self::Corne3x6,
            KeyboardEnum::FerrisSweep => Self::FerrisSweep,
            KeyboardEnum::Lily58 => Self::Lily58,
            KeyboardEnum::Sofle => Self::Sofle,
            KeyboardEnum::Kyria => Self::Kyria,
            KeyboardEnum::Ergodox => Self::Ergodox,
            KeyboardEnum::Moonlander => Self::Moonlander,
            KeyboardEnum::Planck => Self::Planck,
        }
    }
}

#[cfg(test)]
#[path = "keyboard_shape_response_test.rs"]
mod keyboard_shape_response_test;
