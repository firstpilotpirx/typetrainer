//! A word list in memory, each word with its frequency.

use async_trait::async_trait;
use typing::{WordListError, WordListRepository, WordListValueObject};

#[derive(Debug, Default)]
pub(crate) struct FakeWordListRepository(pub(crate) Vec<(String, u64)>);

#[async_trait]
impl WordListRepository for FakeWordListRepository {
    async fn load(&self) -> Result<WordListValueObject, WordListError> {
        let entries = self.0.iter();
        let entries = entries.map(|(word, frequency)| (word.as_str(), *frequency));
        WordListValueObject::from_frequencies(entries).ok_or_else(|| WordListError::Empty {
            file: "fake".to_owned(),
        })
    }
}
