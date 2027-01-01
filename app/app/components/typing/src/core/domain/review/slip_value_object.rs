//! One mistake while the presses are read.

use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;

/// Where a mistake began, its letters, and the numbers of the presses that opened and closed it.
#[derive(Debug)]
pub(crate) struct SlipValueObject {
    pub(crate) place: KeyPlaceValueObject,
    pub(crate) needed: String,
    pub(crate) typed: String,
    pub(crate) erased: u32,
    opened: usize,
    closed: Option<usize>,
}

impl SlipValueObject {
    /// The mistake a press began, with the number of that press.
    pub(crate) fn begin(press: &KeyEventValueObject, number: usize) -> Self {
        let mut slip = Self {
            place: press.place,
            needed: String::new(),
            typed: String::new(),
            erased: 0,
            opened: number,
            closed: None,
        };
        slip.collect(press);
        slip
    }

    /// Takes in a wrong letter of the same row.
    pub(crate) fn collect(&mut self, press: &KeyEventValueObject) {
        self.needed.push(press.expected);
        self.typed.extend(press.typed.letter());
    }

    pub(crate) fn is_open(&self) -> bool {
        self.closed.is_none()
    }

    /// The right letter stands in its place for the first time.
    pub(crate) fn close(&mut self, number: usize) {
        self.closed.get_or_insert(number);
    }

    /// Whether it was open from that press to the next one; one never closed gives no time.
    pub(crate) fn covers(&self, number: usize) -> bool {
        self.closed
            .is_some_and(|closed| (self.opened..closed).contains(&number))
    }
}

#[cfg(test)]
#[path = "slip_value_object_test.rs"]
mod slip_value_object_test;
