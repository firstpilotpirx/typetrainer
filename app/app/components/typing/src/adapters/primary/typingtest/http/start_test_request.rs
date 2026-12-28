//! What the page sends to get a new test.

use serde::Deserialize;

/// The wish for a new test.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartTestRequest {
    /// How long the test lasts: 60 or 120.
    pub(crate) seconds: u16,
}

#[cfg(test)]
#[path = "start_test_request_test.rs"]
mod start_test_request_test;
