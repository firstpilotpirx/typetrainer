//! The new test the page gets.

use serde::Serialize;

use crate::core::domain::typing_test_entity::TypingTestEntity;

/// A new test.
#[derive(Debug, Serialize)]
pub(crate) struct StartTestResponse {
    pub(crate) id: String,
    pub(crate) seconds: u16,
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
