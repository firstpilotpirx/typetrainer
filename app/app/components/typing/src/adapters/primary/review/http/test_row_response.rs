//! One test of a list.

use serde::Serialize;
use utoipa::ToSchema;

use super::finished_test_response::{accuracy, record_of_a_finished_test};
use crate::adapters::primary::typingtest::http::speed_point_response::from_thousandths;
use crate::core::domain::review::test_row_value_object::TestRowValueObject;

record_of_a_finished_test! {
    /// One finished test or practice.
    #[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct TestRowResponse {
        /// The id of the test.
        pub(crate) test: String,
    } {
        pub(crate) mistakes: u32,
        /// How many of them stayed.
        pub(crate) left: u32,
    }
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

#[cfg(test)]
#[path = "test_row_response_test.rs"]
mod test_row_response_test;
