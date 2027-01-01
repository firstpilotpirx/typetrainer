//! What was typed in a period, in the order of time.

use std::collections::{BTreeMap, HashMap};

use jiff::Timestamp;
use jiff::civil::Date;

use super::spot_courses_value_object::NumberedSamples;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;

/// A day, and for one test in it its time and its number.
type Order = (Date, Option<(Timestamp, usize)>);

/// The samples of a day or of one test, by the numbers of the spots.
#[derive(Debug)]
pub(crate) struct WeakMomentValueObject {
    /// The start of its first test in the journal.
    pub(crate) start: StartTimeValueObject,
    pub(crate) samples: HashMap<usize, SamplesValueObject>,
}

/// The days of the period or, when each test is a moment of its own, its tests.
#[derive(Debug)]
pub(crate) struct WeakMomentsValueObject {
    each_test: bool,
    moments: BTreeMap<Order, WeakMomentValueObject>,
}

impl WeakMomentsValueObject {
    pub(crate) fn new(each_test: bool) -> Self {
        Self {
            each_test,
            moments: BTreeMap::new(),
        }
    }

    /// Takes in a test.
    pub(crate) fn add(&mut self, start: &StartTimeValueObject, samples: NumberedSamples) {
        let number = self.moments.len();
        let of_test = self.each_test.then(|| (start.instant(), number));
        let moment = self
            .moments
            .entry((start.day(), of_test))
            .or_insert_with(|| WeakMomentValueObject {
                start: start.clone(),
                samples: HashMap::new(),
            });
        for (spot, samples) in samples {
            moment.samples.entry(spot).or_default().add(samples);
        }
    }

    /// The moments by their days, the oldest first.
    pub(crate) fn days(self) -> Vec<(Date, Vec<WeakMomentValueObject>)> {
        let mut days: Vec<(Date, Vec<WeakMomentValueObject>)> = Vec::new();
        for ((day, _), moment) in self.moments {
            match days.last_mut() {
                Some((known, held)) if *known == day => held.push(moment),
                _ => days.push((day, vec![moment])),
            }
        }
        days
    }
}

#[cfg(test)]
#[path = "weak_moments_value_object_test.rs"]
mod weak_moments_value_object_test;
