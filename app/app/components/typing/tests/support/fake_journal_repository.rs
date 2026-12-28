//! A journal in memory.

use async_trait::async_trait;
use typing::{JournalError, JournalRepository, TestWordsValueObject};

/// Holds the words of the typed tests, the oldest first.
#[derive(Debug, Default)]
pub(crate) struct FakeJournalRepository(pub(crate) Vec<TestWordsValueObject>);

#[async_trait]
impl JournalRepository for FakeJournalRepository {
    async fn typed_tests(&self) -> Result<Vec<TestWordsValueObject>, JournalError> {
        Ok(self.0.clone())
    }
}
