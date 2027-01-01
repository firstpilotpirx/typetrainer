//! Which lesson the user starts.

/// Single items of a course, typed together, or the mix of a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LessonChoiceEnum {
    Items(Vec<String>),
    Mix(String),
}

#[cfg(test)]
#[path = "lesson_choice_enum_test.rs"]
mod lesson_choice_enum_test;
