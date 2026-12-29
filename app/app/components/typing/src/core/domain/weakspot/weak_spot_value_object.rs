//! One weak spot as it is shown.

use super::samples_value_object::SamplesValueObject;
use super::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

/// The group of a spot that has no narrower one.
const EVERY: &str = "all";

/// A spot with its share of right samples and its time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WeakSpotValueObject {
    key: SpotKeyValueObject,
    right: u32,
    delay_ms: Option<u32>,
}

impl WeakSpotValueObject {
    /// The share of right ones comes from `shown`, the time from all samples.
    pub(crate) fn new(
        key: SpotKeyValueObject,
        shown: SamplesValueObject,
        all: SamplesValueObject,
    ) -> Self {
        Self {
            key,
            right: shown.right_share(),
            delay_ms: all.time_ms(),
        }
    }

    pub(crate) fn kind(&self) -> PracticeKindEnum {
        self.key.kind
    }

    pub(crate) fn name(&self) -> &str {
        &self.key.name
    }

    /// The group of practice it belongs to: the size of a combination, or all of the kind.
    pub(crate) fn group(&self) -> String {
        match self.key.kind {
            PracticeKindEnum::Combinations => self.key.name.chars().count().to_string(),
            PracticeKindEnum::Letters
            | PracticeKindEnum::Words
            | PracticeKindEnum::Numbers
            | PracticeKindEnum::Symbols => EVERY.to_owned(),
        }
    }

    /// The share of right samples in thousandths of a percent.
    pub(crate) fn right(&self) -> u32 {
        self.right
    }

    pub(crate) fn delay_ms(&self) -> Option<u32> {
        self.delay_ms
    }

    /// Whether both are combinations and one holds the other.
    pub(crate) fn doubles(&self, other: &Self) -> bool {
        let combinations = [self, other].map(|spot| spot.kind() == PracticeKindEnum::Combinations);
        combinations == [true, true]
            && (self.name().contains(other.name()) || other.name().contains(self.name()))
    }
}

#[cfg(test)]
#[path = "weak_spot_value_object_test.rs"]
mod weak_spot_value_object_test;
