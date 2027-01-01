//! How one spot went up to now.

use jiff::civil::Date;

use super::weak_row_value_object::WeakRowValueObject;
use super::weak_state_enum::WeakStateEnum;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_history_value_object::SpotHistoryValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::weak_spot_policy::WeakSpotPolicy;

/// A spot, its samples so far and when it was weak. It is shown in the period once it was weak at
/// the end of a day.
#[derive(Debug)]
pub(crate) struct SpotCourseValueObject {
    key: SpotKeyValueObject,
    history: SpotHistoryValueObject,
    weak: bool,
    weak_before: bool,
    /// The samples that made it weak, at the end of the first day it was.
    then: Option<SamplesValueObject>,
    typed_since: bool,
}

impl SpotCourseValueObject {
    pub(crate) fn new(key: SpotKeyValueObject) -> Self {
        Self {
            key,
            history: SpotHistoryValueObject::default(),
            weak: false,
            weak_before: false,
            then: None,
            typed_since: false,
        }
    }

    pub(crate) fn key(&self) -> &SpotKeyValueObject {
        &self.key
    }

    pub(crate) fn is_weak(&self) -> bool {
        self.weak
    }

    /// Whether it has enough samples.
    pub(crate) fn is_judged(&self) -> bool {
        WeakSpotPolicy::is_judged(&self.key, &self.history)
    }

    /// Takes in samples of a day; `judge` tells what they change.
    pub(crate) fn add(&mut self, day: Date, samples: SamplesValueObject) {
        self.history.add(day, samples);
        self.typed_since = true;
    }

    /// Finds out whether it is weak by mistakes now.
    pub(crate) fn judge(&mut self) {
        self.weak = WeakSpotPolicy::is_mistyped(&self.key, &self.history);
    }

    /// Ends the last day before the period.
    pub(crate) fn begin_period(&mut self) {
        self.judge();
        self.weak_before = self.weak;
        self.end_day();
    }

    pub(crate) fn end_day(&mut self) {
        if self.weak && self.then.is_none() {
            self.then = Some(self.history.worse(self.key.fewest_samples()));
            self.typed_since = false;
        }
    }

    /// Its samples now and its row; nothing when it is not shown.
    pub(crate) fn row(
        &self,
        typed_before: bool,
    ) -> Option<(SamplesValueObject, WeakRowValueObject)> {
        let then = self.then?;
        let now = if self.typed_since {
            self.history.now(self.key.fewest_samples())
        } else {
            then
        };
        let (then, share) = (then.right_share(), now.right_share());
        let state = if !self.weak {
            WeakStateEnum::Learned
        } else if typed_before && !self.weak_before {
            WeakStateEnum::New
        } else {
            WeakStateEnum::of_change(then, share)
        };
        let row = WeakRowValueObject {
            name: self.key.name.clone(),
            then,
            now: share,
            state,
        };
        Some((now, row))
    }
}

#[cfg(test)]
#[path = "spot_course_value_object_test.rs"]
mod spot_course_value_object_test;
