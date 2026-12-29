//! A word list in memory.

use async_trait::async_trait;
use typing::{WordListError, WordListRepository, WordListValueObject};

#[derive(Debug, Default)]
pub(crate) struct FakeWordListRepository(pub(crate) Vec<String>);

#[async_trait]
impl WordListRepository for FakeWordListRepository {
    async fn load(&self) -> Result<WordListValueObject, WordListError> {
        let entries = self.0.iter().map(String::as_str);
        WordListValueObject::from_entries(entries).ok_or_else(|| WordListError::Empty {
            file: "fake".to_owned(),
        })
    }
}
