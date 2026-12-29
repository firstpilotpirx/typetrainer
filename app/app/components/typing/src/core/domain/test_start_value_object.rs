//! How a typed test began.

use super::practice::practice_choice_value_object::PracticeChoiceValueObject;
use super::start_time_value_object::StartTimeValueObject;
use super::test_length_value_object::TestLengthValueObject;
use super::test_words_value_object::TestWordsValueObject;

/// The test the user began to type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestStartValueObject {
    pub length: TestLengthValueObject,
    pub started_at: StartTimeValueObject,
    pub words: TestWordsValueObject,
    /// What was trained; nothing in a normal test.
    pub practice: Option<PracticeChoiceValueObject>,
}

#[cfg(test)]
#[path = "test_start_value_object_test.rs"]
mod test_start_value_object_test;
