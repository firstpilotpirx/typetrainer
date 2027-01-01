//! The tests of a period.

use serde::Serialize;
use utoipa::ToSchema;

use super::corrections_response::CorrectionsResponse;
use super::test_row_response::TestRowResponse;
use crate::core::domain::review::test_list_value_object::TestListValueObject;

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
