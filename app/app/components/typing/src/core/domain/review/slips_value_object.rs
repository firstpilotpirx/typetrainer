//! The mistakes of a test while its presses are read.

use super::slip_value_object::SlipValueObject;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;

/// The mistakes so far, the erased letters, and the places erased since the last letter.
#[derive(Debug, Default)]
pub(crate) struct SlipsValueObject {
    slips: Vec<SlipValueObject>,
    erased: u32,
    run: Vec<KeyPlaceValueObject>,
}

impl SlipsValueObject {
    pub(crate) fn begin(&mut self, slip: SlipValueObject) {
        self.slips.push(slip);
    }

    /// The mistake whose row of wrong letters goes on.
    pub(crate) fn last(&mut self) -> Option<&mut SlipValueObject> {
        self.slips.last_mut()
    }

    /// Closes the mistakes that began at a place which is right now.
    pub(crate) fn close(&mut self, place: KeyPlaceValueObject, number: usize) {
        for slip in self.slips.iter_mut().filter(|slip| slip.place == place) {
            slip.close(number);
        }
    }

    /// Takes in an erased letter.
    pub(crate) fn erase(&mut self, place: KeyPlaceValueObject) {
        self.erased += 1;
        self.run.push(place);
    }

    /// Ends a run of Backspace: each of its places belongs to the last open mistake at or before
    /// it that the run reaches.
    pub(crate) fn end_run(&mut self) {
        let run = std::mem::take(&mut self.run);
        let Some(&lowest) = run.iter().min() else {
            return;
        };
        for place in run {
            let reached = self
                .slips
                .iter_mut()
                .filter(|slip| slip.is_open() && (lowest..=place).contains(&slip.place));
            if let Some(slip) = reached.max_by_key(|slip| slip.place) {
                slip.erased += 1;
            }
        }
    }

    /// The erased letters, also those of no mistake.
    pub(crate) fn erased(&self) -> u32 {
        self.erased
    }

    pub(crate) fn all(&self) -> &[SlipValueObject] {
        &self.slips
    }
}

#[cfg(test)]
#[path = "slips_value_object_test.rs"]
mod slips_value_object_test;
