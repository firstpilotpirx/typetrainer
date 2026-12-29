//! Where the words come from.

use async_trait::async_trait;

use super::word_list_error::WordListError;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// Holds the word list.
#[async_trait]
pub trait WordListRepository: Send + Sync + std::fmt::Debug {
    /// Loads the whole list.
    ///
    /// # Errors
    ///
    /// Fails when the list cannot be read or holds no word.
    async fn load(&self) -> Result<WordListValueObject, WordListError>;
}
