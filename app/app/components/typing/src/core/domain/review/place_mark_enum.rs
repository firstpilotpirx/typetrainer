//! How a place of the text went.

/// What the review shows of a typed place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlaceMarkEnum {
    Right,
    /// Held a wrong letter and is right at the end.
    Corrected,
    /// Wrong at the end.
    Wrong,
}

impl PlaceMarkEnum {
    pub(crate) fn of(right: bool, slipped: bool) -> Self {
        match (right, slipped) {
            (true, false) => Self::Right,
            (true, true) => Self::Corrected,
            (false, _) => Self::Wrong,
        }
    }
}

#[cfg(test)]
#[path = "place_mark_enum_test.rs"]
mod place_mark_enum_test;
