//! The layout of the letters, every one the trainer knows.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::layout::layout_enum::LayoutEnum;

/// The places of the letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LetterLayoutResponse {
    Qwerty,
    Colemak,
    ColemakDh,
    Dvorak,
}

impl From<LayoutEnum> for LetterLayoutResponse {
    fn from(layout: LayoutEnum) -> Self {
        match layout {
            LayoutEnum::Qwerty => Self::Qwerty,
            LayoutEnum::Colemak => Self::Colemak,
            LayoutEnum::ColemakDh => Self::ColemakDh,
            LayoutEnum::Dvorak => Self::Dvorak,
        }
    }
}

#[cfg(test)]
#[path = "letter_layout_response_test.rs"]
mod letter_layout_response_test;
