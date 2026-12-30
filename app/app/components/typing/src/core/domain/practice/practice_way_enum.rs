//! Who picks what is trained.

/// Practice of what the user chose, or of the user's own mistakes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PracticeWayEnum {
    #[default]
    Random,
    Mistakes,
}

#[cfg(test)]
#[path = "practice_way_enum_test.rs"]
mod practice_way_enum_test;
