//! A part of a course.

use super::lesson_value_object::LessonValueObject;

/// The fewest items a mix is made of.
const FEWEST_MIXED: usize = 2;

/// Lessons shown under one title, in the order to type them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LessonPartValueObject {
    pub(crate) id: String,
    pub(crate) lessons: Vec<LessonValueObject>,
}

impl LessonPartValueObject {
    /// A lesson of every item.
    pub(crate) fn of_items(id: &str, items: Vec<String>) -> Self {
        Self {
            id: id.to_owned(),
            lessons: items.into_iter().map(LessonValueObject::of_item).collect(),
        }
    }

    /// A lesson of every item and the mix of them all, which has the name of the part.
    pub(crate) fn with_mix(id: &str, items: Vec<String>) -> Self {
        Self::of_items(id, items.clone()).and_mix(id, items)
    }

    /// The same part with one more mix, when there are enough items for it.
    pub(crate) fn and_mix(mut self, group: &str, items: Vec<String>) -> Self {
        if items.len() >= FEWEST_MIXED {
            self.lessons
                .push(LessonValueObject::of_mix(group.to_owned(), items));
        }
        self
    }
}

#[cfg(test)]
#[path = "lesson_part_value_object_test.rs"]
mod lesson_part_value_object_test;
