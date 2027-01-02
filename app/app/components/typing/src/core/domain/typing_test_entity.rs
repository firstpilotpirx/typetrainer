//! One test the user can type.

use super::ladder::ladder_start_value_object::LadderStartValueObject;
use super::layout::layout_enum::LayoutEnum;
use super::practice::practice_choice_value_object::PracticeChoiceValueObject;
use super::practice::practice_way_enum::PracticeWayEnum;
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
    steps: Option<LadderStartValueObject>,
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
            steps: None,
        }
    }

    /// Practice by steps; its text is the words of its first lines.
    pub(crate) fn by_steps(
        id: TestIdValueObject,
        length: TestLengthValueObject,
        steps: LadderStartValueObject,
    ) -> Self {
        let words = TestWordsValueObject::new(steps.words());
        Self {
            steps: Some(steps),
            ..Self::new(id, length, words, None)
        }
    }

    /// The mistakes and the first lines of practice by steps; nothing for any other test.
    pub(crate) fn steps(&self) -> Option<&LadderStartValueObject> {
        self.steps.as_ref()
    }

    /// The layout of practice by steps with a letter in it.
    pub(crate) fn layout(&self) -> Option<LayoutEnum> {
        self.steps.as_ref()?.layout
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

    /// The mistakes a practice by mistakes trains, the worst first; nothing for any other test.
    pub(crate) fn trained(&self) -> Option<&[String]> {
        let practice = self.practice.as_ref()?;
        match practice.way() {
            PracticeWayEnum::Random => None,
            PracticeWayEnum::Mistakes => Some(practice.chosen()),
        }
    }
}

#[cfg(test)]
#[path = "typing_test_entity_test.rs"]
mod typing_test_entity_test;
