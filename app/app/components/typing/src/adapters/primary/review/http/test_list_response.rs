//! The tests of a period.

use serde::Serialize;
use utoipa::ToSchema;

use super::corrections_response::CorrectionsResponse;
use crate::adapters::primary::typingtest::http::speed_point_response::from_thousandths;
use crate::core::domain::review::test_list_value_object::TestListValueObject;
use crate::core::domain::review::test_row_value_object::TestRowValueObject;

/// One finished test or practice.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TestRowResponse {
    /// The id of the test.
    pub(crate) test: String,
    /// The time of its first letter.
    pub(crate) started_at: String,
    /// How long it lasted.
    pub(crate) seconds: u32,
    /// Words per minute.
    #[schema(minimum = 0)]
    pub(crate) speed: f64,
    /// Percent of the letter presses that were right.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) accuracy: f64,
    pub(crate) mistakes: u32,
    /// How many of them stayed.
    pub(crate) left: u32,
}

impl From<&TestRowValueObject> for TestRowResponse {
    fn from(row: &TestRowValueObject) -> Self {
        Self {
            test: row.test.as_str().to_owned(),
            started_at: row.started_at.as_str().to_owned(),
            seconds: row.seconds,
            speed: from_thousandths(row.speed),
            accuracy: from_thousandths(row.accuracy),
            mistakes: row.mistakes,
            left: row.left,
        }
    }
}

/// The finished tests or practices of a period.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TestListResponse {
    /// How many there are.
    pub(crate) count: usize,
    /// The sums over all of them.
    pub(crate) corrections: CorrectionsResponse,
    /// The newest first.
    pub(crate) rows: Vec<TestRowResponse>,
}

impl From<TestListValueObject> for TestListResponse {
    fn from(list: TestListValueObject) -> Self {
        Self {
            count: list.count,
            corrections: list.corrections.into(),
            rows: list.rows.iter().map(TestRowResponse::from).collect(),
        }
    }
}

#[cfg(test)]
#[path = "test_list_response_test.rs"]
mod test_list_response_test;
