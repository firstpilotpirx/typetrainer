//! The test the page shows, sent with its first keys.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

/// What the trainer needs to know of a test it may have forgotten.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartedTestRequest {
    /// How long the test lasts: 60 or 120.
    #[schema(minimum = 60, maximum = 120, multiple_of = 60)]
    pub(crate) seconds: u16,
    /// The text, word by word.
    #[schema(min_items = 1)]
    pub(crate) words: Vec<String>,
    /// The date and time of the first letter with the offset of the time zone.
    #[schema(format = DateTime)]
    pub(crate) started_at: String,
}

impl TryFrom<StartedTestRequest> for TestStartValueObject {
    type Error = &'static str;

    fn try_from(request: StartedTestRequest) -> Result<Self, Self::Error> {
        if request.words.is_empty() {
            return Err("words holds the words of the test");
        }
        Ok(Self {
            length: TestLengthEnum::from_seconds(request.seconds).ok_or("seconds is 60 or 120")?,
            started_at: StartTimeValueObject::from_text(&request.started_at)
                .ok_or("started_at is a date and time with an offset")?,
            words: TestWordsValueObject::new(request.words),
        })
    }
}

#[cfg(test)]
#[path = "started_test_request_test.rs"]
mod started_test_request_test;
