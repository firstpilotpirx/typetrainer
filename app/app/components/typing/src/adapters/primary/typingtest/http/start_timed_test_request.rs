//! What the page sends to get a new test.

use serde::Deserialize;
use utoipa::ToSchema;

/// Why a length was refused.
pub(crate) const REFUSED_LENGTH: &str = "seconds is a whole number from 10 to 300";

/// The wish for a new test.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartTimedTestRequest {
    /// How long the test lasts: 10 to 300.
    #[schema(minimum = 10, maximum = 300)]
    pub(crate) seconds: u16,
}

#[cfg(test)]
#[path = "start_timed_test_request_test.rs"]
mod start_timed_test_request_test;
