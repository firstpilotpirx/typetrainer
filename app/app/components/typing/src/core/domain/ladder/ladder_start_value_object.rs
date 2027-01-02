//! What practice by steps trains.

use super::ladder_line_value_object::LadderLineValueObject;
use super::lesson_mark_value_object::LessonMarkValueObject;
use crate::core::domain::layout_enum::LayoutEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// Every picked mistake in the order of the turns, and the lines made so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LadderStartValueObject {
    pub spots: Vec<SpotKeyValueObject>,
    pub lines: Vec<LadderLineValueObject>,
    /// Only a lesson has it.
    pub lesson: Option<LessonMarkValueObject>,
    /// The layout it was started in; only practice with a letter has it.
    pub layout: Option<LayoutEnum>,
}

impl LadderStartValueObject {
    /// The same practice started in that layout, which is kept only when a letter is trained.
    pub(crate) fn in_layout(mut self, layout: Option<LayoutEnum>) -> Self {
        let mut kinds = self.spots.iter().map(|spot| spot.kind);
        let has_letter = kinds.any(|kind| kind == PracticeKindEnum::Letters);
        self.layout = layout.filter(|_| has_letter);
        self
    }

    /// The text: the words of every line.
    #[must_use]
    pub fn words(&self) -> Vec<String> {
        let lines = self.lines.iter();
        lines.flat_map(|line| line.words.clone()).collect()
    }

    /// Whether the practice is a lesson.
    pub(crate) fn is_lesson(&self) -> bool {
        self.lesson.is_some()
    }
}

#[cfg(test)]
#[path = "ladder_start_value_object_test.rs"]
mod ladder_start_value_object_test;
