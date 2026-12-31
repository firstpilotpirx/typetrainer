//! How a typed test began.

use super::ladder::ladder_line_value_object::LadderLineValueObject;
use super::ladder::ladder_start_value_object::LadderStartValueObject;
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
    /// What practice of a choice trained; nothing in any other test.
    pub practice: Option<PracticeChoiceValueObject>,
    /// The mistakes of practice by steps and its lines so far; nothing in any other test.
    pub steps: Option<LadderStartValueObject>,
}

impl TestStartValueObject {
    /// Whether it was practice of any way and no normal test.
    pub(crate) fn is_practice(&self) -> bool {
        self.practice.is_some() || self.steps.is_some()
    }

    /// Lets the text grow by a line; only practice by steps grows.
    pub(crate) fn add_line(&mut self, line: LadderLineValueObject) {
        if let Some(steps) = &mut self.steps {
            self.words.extend(&line.words);
            steps.lines.push(line);
        }
    }
}

#[cfg(test)]
#[path = "test_start_value_object_test.rs"]
mod test_start_value_object_test;
