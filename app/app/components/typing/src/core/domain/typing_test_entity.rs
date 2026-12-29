//! One test the user can type.

use super::practice::practice_choice_value_object::PracticeChoiceValueObject;
use super::test_id_value_object::TestIdValueObject;
use super::test_length_value_object::TestLengthValueObject;
use super::test_words_value_object::TestWordsValueObject;

/// A test with its words.
#[derive(Debug, Clone)]
pub(crate) struct TypingTestEntity {
    id: TestIdValueObject,
    length: TestLengthValueObject,
    words: TestWordsValueObject,
    practice: Option<PracticeChoiceValueObject>,
}

impl TypingTestEntity {
    pub(crate) fn new(
        id: TestIdValueObject,
        length: TestLengthValueObject,
        words: TestWordsValueObject,
        practice: Option<PracticeChoiceValueObject>,
    ) -> Self {
        Self {
            id,
            length,
            words,
            practice,
        }
    }

    pub(crate) fn id(&self) -> &TestIdValueObject {
        &self.id
    }

    pub(crate) fn length(&self) -> TestLengthValueObject {
        self.length
    }

    pub(crate) fn words(&self) -> &TestWordsValueObject {
        &self.words
    }

    /// What it trains; nothing for a normal test.
    pub(crate) fn practice(&self) -> Option<&PracticeChoiceValueObject> {
        self.practice.as_ref()
    }
}

#[cfg(test)]
#[path = "typing_test_entity_test.rs"]
mod typing_test_entity_test;
