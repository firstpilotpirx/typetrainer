//! What the page sends to get a new test.

use serde::Deserialize;
use utoipa::ToSchema;

/// The wish for a new test.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartTestRequest {
    /// How long the test lasts: 60 or 120.
    #[schema(minimum = 60, maximum = 120, multiple_of = 60)]
    pub(crate) seconds: u16,
}

#[cfg(test)]
#[path = "start_test_request_test.rs"]
mod start_test_request_test;
