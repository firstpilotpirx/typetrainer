//! A piece of the reviewed text.

use super::place_mark_enum::PlaceMarkEnum;

/// Letters of the text that follow each other and went the same way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MarkedRunValueObject {
    pub(crate) letters: String,
    pub(crate) mark: PlaceMarkEnum,
}

impl MarkedRunValueObject {
    /// Joins neighbours with the same mark.
    pub(crate) fn join(places: impl IntoIterator<Item = (char, PlaceMarkEnum)>) -> Vec<Self> {
        let mut runs: Vec<Self> = Vec::new();
        for (letter, mark) in places {
            match runs.last_mut() {
                Some(run) if run.mark == mark => run.letters.push(letter),
                _ => runs.push(Self {
                    letters: letter.to_string(),
                    mark,
                }),
            }
        }
        runs
    }
}

#[cfg(test)]
#[path = "marked_run_value_object_test.rs"]
mod marked_run_value_object_test;
