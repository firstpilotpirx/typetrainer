//! The record of everything typed.

use async_trait::async_trait;

use super::journal_error::JournalError;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

/// Holds the tests the user typed.
#[async_trait]
pub trait JournalRepository: Send + Sync + std::fmt::Debug {
    /// The words of every typed test, the oldest first.
    ///
    /// # Errors
    ///
    /// Fails when the journal cannot be read.
    async fn typed_tests(&self) -> Result<Vec<TestWordsValueObject>, JournalError>;
}
