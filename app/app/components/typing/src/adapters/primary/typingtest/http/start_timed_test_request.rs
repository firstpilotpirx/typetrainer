//! What the page sends to get a new test.

use serde::Deserialize;
use utoipa::ToSchema;

use super::practice_request::{PracticeRequest, choice};
use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::test_length_value_object::TestLengthValueObject;

/// Why a length was refused.
pub(crate) const REFUSED_LENGTH: &str = "seconds is a whole number from 10 to 300";

/// The wish for a new test.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartTimedTestRequest {
    /// How long the test lasts: 10 to 300.
    #[schema(minimum = 10, maximum = 300)]
    pub(crate) seconds: u16,
    /// What to train; left out for a normal test.
    pub(crate) practice: Option<PracticeRequest>,
}

impl StartTimedTestRequest {
    /// The length and the practice; an error is the reason for the user.
    pub(crate) fn wish(
        self,
    ) -> Result<(TestLengthValueObject, Option<PracticeChoiceValueObject>), String> {
        let length = TestLengthValueObject::from_seconds(self.seconds).ok_or(REFUSED_LENGTH)?;
        Ok((length, choice(self.practice)?))
    }
}

#[cfg(test)]
#[path = "start_timed_test_request_test.rs"]
mod start_timed_test_request_test;
