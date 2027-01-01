//! The weak letters, combinations or words of a period.

use serde::Serialize;
use utoipa::ToSchema;

use super::slot_response::SlotResponse;
use super::weak_state_response::WeakStateResponse;
use crate::adapters::primary::typingtest::http::speed_point_response::from_thousandths;
use crate::core::domain::statistics::progress_point_value_object::ProgressPointValueObject;
use crate::core::domain::weakprogress::weak_kind_value_object::WeakKindValueObject;
use crate::core::domain::weakprogress::weak_row_value_object::WeakRowValueObject;

/// How many were weak at the end of a test or of some days in which something was typed.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakPointResponse {
    /// The start time of the test, or the first date of the days.
    pub(crate) from: String,
    pub(crate) slot: SlotResponse,
    pub(crate) weak: usize,
}

impl From<ProgressPointValueObject<usize>> for WeakPointResponse {
    fn from(point: ProgressPointValueObject<usize>) -> Self {
        Self {
            from: point.from,
            slot: point.slot.into(),
            weak: point.figures,
        }
    }
}

/// One letter, combination or word that was weak in the period.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakRowResponse {
    /// The letter, combination or word itself.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// Percent of the right ones when the period began, or when it became weak in it.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) then: f64,
    /// Percent of the right ones on the last 3 days it was typed.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) now: f64,
    pub(crate) state: WeakStateResponse,
}

impl From<WeakRowValueObject> for WeakRowResponse {
    fn from(row: WeakRowValueObject) -> Self {
        Self {
            name: row.name,
            then: from_thousandths(row.then),
            now: from_thousandths(row.now),
            state: row.state.into(),
        }
    }
}

/// Those that were weak by mistakes at any time in the period.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakKindResponse {
    /// How many are weak at the end of the period.
    pub(crate) weak: usize,
    /// How many were learned in it.
    pub(crate) learned: usize,
    /// How many are weak at its end and were not when it began.
    pub(crate) new: usize,
    /// Whether any had enough samples to be judged.
    pub(crate) judged: bool,
    /// How many were weak over the period, the oldest first; without a point where nothing was
    /// typed.
    pub(crate) points: Vec<WeakPointResponse>,
    /// How many were weak at any time in the period.
    pub(crate) count: usize,
    /// The weak ones first, the smallest share now first, then the learned ones.
    pub(crate) rows: Vec<WeakRowResponse>,
}

impl From<WeakKindValueObject> for WeakKindResponse {
    fn from(kind: WeakKindValueObject) -> Self {
        Self {
            weak: kind.weak,
            learned: kind.learned,
            new: kind.new,
            judged: kind.judged,
            points: kind.points.into_iter().map(Into::into).collect(),
            count: kind.count,
            rows: kind.rows.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
#[path = "weak_kind_response_test.rs"]
mod weak_kind_response_test;
