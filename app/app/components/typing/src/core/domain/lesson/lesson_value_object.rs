//! One lesson of a course.

use super::lesson_state_enum::LessonStateEnum;

/// A lesson of one item, or a mix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LessonValueObject {
    /// The item, or for a mix the name of its group.
    pub(crate) name: String,
    pub(crate) mix: bool,
    /// What it trains; nothing for a mix of words, which takes new ones every time.
    pub(crate) items: Vec<String>,
    pub(crate) state: LessonStateEnum,
}

impl LessonValueObject {
    pub(crate) fn of_item(name: String) -> Self {
        Self {
            items: vec![name.clone()],
            name,
            mix: false,
            state: LessonStateEnum::New,
        }
    }

    pub(crate) fn of_mix(group: String, items: Vec<String>) -> Self {
        Self {
            name: group,
            mix: true,
            items,
            state: LessonStateEnum::New,
        }
    }
}

#[cfg(test)]
#[path = "lesson_value_object_test.rs"]
mod lesson_value_object_test;
