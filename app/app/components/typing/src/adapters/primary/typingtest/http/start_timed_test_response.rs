//! The new test the page gets.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::typing_test_entity::TypingTestEntity;

/// A new test.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartTimedTestResponse {
    /// 32 hexadecimal digits.
    #[schema(pattern = "^[0-9a-f]{32}$")]
    pub(crate) id: String,
    /// How long the test lasts: 10 to 300.
    #[schema(minimum = 10, maximum = 300)]
    pub(crate) seconds: u16,
    /// The text, word by word.
    #[schema(min_items = 1)]
    pub(crate) words: Vec<String>,
    /// The mistakes a practice by mistakes trains, the worst first; no other test has them.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) trained: Option<Vec<String>>,
}

impl From<&TypingTestEntity> for StartTimedTestResponse {
    fn from(test: &TypingTestEntity) -> Self {
        Self {
            id: test.id().as_str().to_owned(),
            seconds: test.length().seconds(),
            words: test.words().words().to_vec(),
            trained: test.trained().map(<[String]>::to_vec),
        }
    }
}

#[cfg(test)]
#[path = "start_timed_test_response_test.rs"]
mod start_timed_test_response_test;
