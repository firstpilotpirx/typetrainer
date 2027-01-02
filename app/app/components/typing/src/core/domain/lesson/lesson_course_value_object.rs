//! The lessons of one kind.

use super::lesson_part_value_object::LessonPartValueObject;
use super::lesson_state_enum::LessonStateEnum;
use super::lesson_value_object::LessonValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

/// A course in its parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LessonCourseValueObject {
    pub(crate) kind: PracticeKindEnum,
    pub(crate) parts: Vec<LessonPartValueObject>,
}

impl LessonCourseValueObject {
    pub(crate) fn total(&self) -> usize {
        self.lessons().count()
    }

    pub(crate) fn passed(&self) -> usize {
        self.lessons().filter(|one| one.state.is_passed()).count()
    }

    /// The lesson to offer: the first one that is not passed, or else the first one to repeat.
    pub(crate) fn next(&self) -> Option<&LessonValueObject> {
        let mut to_repeat = self.lessons();
        self.lessons()
            .find(|one| !one.state.is_passed())
            .or_else(|| to_repeat.find(|one| one.state == LessonStateEnum::Repeat))
    }

    /// The mix of a group.
    pub(crate) fn mix(&self, group: &str) -> Option<&LessonValueObject> {
        self.lessons().find(|one| one.mix && one.name == group)
    }

    fn lessons(&self) -> impl Iterator<Item = &LessonValueObject> {
        self.parts.iter().flat_map(|part| &part.lessons)
    }
}

#[cfg(test)]
#[path = "lesson_course_value_object_test.rs"]
mod lesson_course_value_object_test;
