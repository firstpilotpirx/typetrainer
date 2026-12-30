//! What one point of the progress covers.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::statistics::slot_enum::SlotEnum;

/// One test, or the days that begin with the date of the point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SlotResponse {
    Test,
    Day,
    TwoDays,
    Week,
    Month,
    Quarter,
    Year,
}

impl From<SlotEnum> for SlotResponse {
    fn from(slot: SlotEnum) -> Self {
        match slot {
            SlotEnum::Test => Self::Test,
            SlotEnum::Day => Self::Day,
            SlotEnum::TwoDays => Self::TwoDays,
            SlotEnum::Week => Self::Week,
            SlotEnum::Month => Self::Month,
            SlotEnum::Quarter => Self::Quarter,
            SlotEnum::Year => Self::Year,
        }
    }
}

#[cfg(test)]
#[path = "slot_response_test.rs"]
mod slot_response_test;
