//! What is known about one spot over all tests.

use jiff::civil::Date;

use super::samples_value_object::SamplesValueObject;

/// How many of the last days a spot was typed show how it goes now.
const LAST_DAYS: usize = 3;
/// Under so many percent of right samples a spot is weak.
const WEAK_UNDER: u64 = 95;
/// From so many percent on, on the last days, a spot is learned.
const LEARNED_FROM: u64 = 98;

/// The samples of all tests and those of the last days the spot was typed.
#[derive(Debug, Default)]
pub(crate) struct SpotHistoryValueObject {
    all: SamplesValueObject,
    days: Vec<(Date, SamplesValueObject)>,
}

impl SpotHistoryValueObject {
    pub(crate) fn add(&mut self, day: Date, samples: SamplesValueObject) {
        self.all.add(samples);
        if let Some((_, known)) = self.days.iter_mut().find(|(known, _)| *known == day) {
            known.add(samples);
            return;
        }
        self.days.push((day, samples));
        self.days.sort_by_key(|&(day, _)| day);
        if self.days.len() > LAST_DAYS {
            self.days.remove(0);
        }
    }

    pub(crate) fn all(&self) -> SamplesValueObject {
        self.all
    }

    /// The samples of the last days, when they are enough.
    fn recent(&self, fewest: u32) -> Option<SamplesValueObject> {
        let mut recent = SamplesValueObject::default();
        for &(_, samples) in &self.days {
            recent.add(samples);
        }
        (recent.all() >= fewest).then_some(recent)
    }

    /// The samples with the smaller share of right ones: all of them or those of the last days.
    pub(crate) fn worse(&self, fewest: u32) -> SamplesValueObject {
        self.recent(fewest)
            .filter(|recent| recent.compare_share(self.all).is_lt())
            .unwrap_or(self.all)
    }

    /// How it goes now: the samples of the last days when they are enough, else all.
    pub(crate) fn now(&self, fewest: u32) -> SamplesValueObject {
        self.recent(fewest).unwrap_or(self.all)
    }

    /// Whether mistakes make the spot weak and it is not learned since.
    pub(crate) fn is_mistyped(&self, fewest: u32) -> bool {
        let learned = self
            .recent(fewest)
            .is_some_and(|recent| recent.reaches(LEARNED_FROM));
        !learned && !self.worse(fewest).reaches(WEAK_UNDER)
    }
}

#[cfg(test)]
#[path = "spot_history_value_object_test.rs"]
mod spot_history_value_object_test;
