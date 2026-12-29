//! What the page sends when a test ends.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;

/// The time was over, or the user stopped the test.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TestEndRequest {
    Time,
    Stopped,
}

/// The end of a test.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FinishTestRequest {
    pub(crate) ended: TestEndRequest,
    /// Milliseconds since the first letter.
    pub(crate) elapsed_ms: u32,
}

impl From<FinishTestRequest> for TestEndingValueObject {
    fn from(request: FinishTestRequest) -> Self {
        Self {
            ended: match request.ended {
                TestEndRequest::Time => TestEndEnum::Time,
                TestEndRequest::Stopped => TestEndEnum::Stopped,
            },
            elapsed_ms: request.elapsed_ms,
        }
    }
}

#[cfg(test)]
#[path = "finish_test_request_test.rs"]
mod finish_test_request_test;
