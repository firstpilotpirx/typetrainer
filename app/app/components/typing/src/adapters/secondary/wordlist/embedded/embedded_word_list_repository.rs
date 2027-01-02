//! The word list inside the program; its source is named in `words/SOURCE.md`.

use async_trait::async_trait;

use crate::core::application::{
    word_list_error::WordListError, word_list_repository::WordListRepository,
};
use crate::core::domain::word_list_value_object::WordListValueObject;

const WORDS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/words/words.txt"));
/// Stands between a word and its frequency.
const BETWEEN: char = '\t';

/// The word of a line and its frequency.
fn entry(line: &str) -> Option<(&str, u64)> {
    let (word, frequency) = line.split_once(BETWEEN)?;
    Some((word, frequency.parse().ok()?))
}

/// Holds the built-in words.
#[derive(Debug)]
pub(crate) struct EmbeddedWordListRepository;

#[async_trait]
impl WordListRepository for EmbeddedWordListRepository {
    async fn load(&self) -> Result<WordListValueObject, WordListError> {
        let entries = WORDS.lines().filter_map(entry);
        WordListValueObject::from_frequencies(entries).ok_or_else(|| WordListError::Empty {
            file: "inside the program".to_owned(),
        })
    }
}

#[cfg(test)]
#[path = "embedded_word_list_repository_test.rs"]
mod embedded_word_list_repository_test;
