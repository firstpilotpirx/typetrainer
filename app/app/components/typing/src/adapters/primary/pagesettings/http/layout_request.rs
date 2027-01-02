//! The layout a call names.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::layout::layout_enum::LayoutEnum;

/// The places of the letters.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayoutRequest {
    Qwerty,
    Colemak,
    ColemakDh,
    Dvorak,
}

impl From<LayoutRequest> for LayoutEnum {
    fn from(layout: LayoutRequest) -> Self {
        match layout {
            LayoutRequest::Qwerty => Self::Qwerty,
            LayoutRequest::Colemak => Self::Colemak,
            LayoutRequest::ColemakDh => Self::ColemakDh,
            LayoutRequest::Dvorak => Self::Dvorak,
        }
    }
}

impl LayoutRequest {
    /// The layout a call means, the normal one when it names none.
    pub(crate) fn meant(named: Option<Self>) -> LayoutEnum {
        named.map(LayoutEnum::from).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "layout_request_test.rs"]
mod layout_request_test;
