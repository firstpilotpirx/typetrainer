//! The report about weak spots.

use super::mixed_up_pair_value_object::MixedUpPairValueObject;
use super::spot_list_value_object::SpotListValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::statistics::spot_row_value_object::SpotRowValueObject;

/// The weak spots of every kind and the mixed up letters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WeakSpotReportValueObject {
    pub(crate) letters: SpotListValueObject,
    pub(crate) combinations: SpotListValueObject,
    pub(crate) words: SpotListValueObject,
    /// Digits and symbols.
    pub(crate) symbols: SpotListValueObject,
    pub(crate) mixed_up: Vec<MixedUpPairValueObject>,
    /// The letters with numbers on the picture of the keyboard.
    pub(crate) keyboard_letters: Vec<SpotRowValueObject>,
}

impl WeakSpotReportValueObject {
    /// The report whose lists `list` finds for the kinds of a card.
    pub(crate) fn new(
        list: impl Fn(&[PracticeKindEnum]) -> SpotListValueObject,
        mixed_up: Vec<MixedUpPairValueObject>,
        keyboard_letters: Vec<SpotRowValueObject>,
    ) -> Self {
        Self {
            letters: list(&[PracticeKindEnum::Letters]),
            combinations: list(&[PracticeKindEnum::Combinations]),
            words: list(&[PracticeKindEnum::Words]),
            symbols: list(&[PracticeKindEnum::Numbers, PracticeKindEnum::Symbols]),
            mixed_up,
            keyboard_letters,
        }
    }
}

#[cfg(test)]
#[path = "weak_spot_report_value_object_test.rs"]
mod weak_spot_report_value_object_test;
