//! The keyboards that the older field of the answer has no name for.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::keyboard_enum::KeyboardEnum;

/// The shape of a keyboard the trainer learned after the Dactyls; a Corne is named by its rows and columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum KeyboardShapeResponse {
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

const SHAPES: [(KeyboardEnum, KeyboardShapeResponse); 10] = [
    (KeyboardEnum::Totem, KeyboardShapeResponse::Totem),
    (KeyboardEnum::Corne3x5, KeyboardShapeResponse::Corne3x5),
    (KeyboardEnum::Corne3x6, KeyboardShapeResponse::Corne3x6),
    (
        KeyboardEnum::FerrisSweep,
        KeyboardShapeResponse::FerrisSweep,
    ),
    (KeyboardEnum::Lily58, KeyboardShapeResponse::Lily58),
    (KeyboardEnum::Sofle, KeyboardShapeResponse::Sofle),
    (KeyboardEnum::Kyria, KeyboardShapeResponse::Kyria),
    (KeyboardEnum::Ergodox, KeyboardShapeResponse::Ergodox),
    (KeyboardEnum::Moonlander, KeyboardShapeResponse::Moonlander),
    (KeyboardEnum::Planck, KeyboardShapeResponse::Planck),
];

impl KeyboardShapeResponse {
    /// The shape of this keyboard, or nothing when the older field names it.
    pub(crate) fn of(keyboard: KeyboardEnum) -> Option<Self> {
        let told = SHAPES.iter().find(|(known, _)| *known == keyboard);
        told.map(|(_, shape)| *shape)
    }
}

#[cfg(test)]
#[path = "keyboard_shape_response_test.rs"]
mod keyboard_shape_response_test;
