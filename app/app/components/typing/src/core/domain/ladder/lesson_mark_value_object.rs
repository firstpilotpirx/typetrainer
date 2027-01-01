//! What makes practice by steps a lesson.

/// The mark of a lesson.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonMarkValueObject {
    /// Whether some words begin with a capital letter.
    pub capitals: bool,
    /// The group a mix trains; nothing for a lesson of single items.
    pub mix: Option<String>,
}

#[cfg(test)]
#[path = "lesson_mark_value_object_test.rs"]
mod lesson_mark_value_object_test;
