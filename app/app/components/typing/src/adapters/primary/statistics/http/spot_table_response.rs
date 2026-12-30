//! The letters, combinations or words of a period.

use serde::Serialize;
use utoipa::ToSchema;

use crate::adapters::primary::typingtest::http::speed_point_response::from_thousandths;
use crate::core::domain::statistics::spot_row_value_object::SpotRowValueObject;
use crate::core::domain::statistics::spot_table_value_object::SpotTableValueObject;

/// One letter, combination or word.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpotRowResponse {
    /// The letter, combination or word itself.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// Percent of the right ones.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) right: f64,
    /// Words per minute; left out when no time was measured.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 0, nullable = false)]
    pub(crate) speed: Option<f64>,
}

impl From<&SpotRowValueObject> for SpotRowResponse {
    fn from(row: &SpotRowValueObject) -> Self {
        Self {
            name: row.name.clone(),
            right: from_thousandths(row.right),
            speed: row.speed.map(from_thousandths),
        }
    }
}

/// Those with enough samples in the period.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpotTableResponse {
    /// How many there are.
    pub(crate) count: usize,
    /// The smallest share of right ones first.
    pub(crate) rows: Vec<SpotRowResponse>,
}

impl From<&SpotTableValueObject> for SpotTableResponse {
    fn from(table: &SpotTableValueObject) -> Self {
        Self {
            count: table.count(),
            rows: table.rows().iter().map(SpotRowResponse::from).collect(),
        }
    }
}

#[cfg(test)]
#[path = "spot_table_response_test.rs"]
mod spot_table_response_test;
