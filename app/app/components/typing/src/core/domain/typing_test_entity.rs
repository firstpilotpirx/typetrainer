//! One test the user can type.

use super::test_id_value_object::TestIdValueObject;
use super::test_length_enum::TestLengthEnum;
use super::test_words_value_object::TestWordsValueObject;

/// A test with its words.
#[derive(Debug, Clone)]
pub(crate) struct TypingTestEntity {
    id: TestIdValueObject,
    length: TestLengthEnum,
    words: TestWordsValueObject,
}

impl TypingTestEntity {
    pub(crate) fn new(
        id: TestIdValueObject,
        length: TestLengthEnum,
        words: TestWordsValueObject,
    ) -> Self {
        Self { id, length, words }
    }

    pub(crate) fn id(&self) -> &TestIdValueObject {
        &self.id
    }

    pub(crate) fn length(&self) -> TestLengthEnum {
        self.length
    }

    pub(crate) fn words(&self) -> &TestWordsValueObject {
        &self.words
    }
}

#[cfg(test)]
#[path = "typing_test_entity_test.rs"]
mod typing_test_entity_test;
