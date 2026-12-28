//! The new test the page gets.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::typing_test_entity::TypingTestEntity;

/// A new test.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartTestResponse {
    /// 32 hexadecimal digits.
    #[schema(pattern = "^[0-9a-f]{32}$")]
    pub(crate) id: String,
    /// How long the test lasts: 60 or 120.
    #[schema(minimum = 60, maximum = 120, multiple_of = 60)]
    pub(crate) seconds: u16,
    /// The text, word by word.
    #[schema(min_items = 1)]
    pub(crate) words: Vec<String>,
}

impl From<&TypingTestEntity> for StartTestResponse {
    fn from(test: &TypingTestEntity) -> Self {
        Self {
            id: test.id().as_str().to_owned(),
            seconds: test.length().seconds(),
            words: test.words().words().to_vec(),
        }
    }
}

#[cfg(test)]
#[path = "start_test_response_test.rs"]
mod start_test_response_test;
