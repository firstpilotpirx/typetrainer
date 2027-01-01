//! A test that counts.

use std::collections::HashMap;

use super::period_part_enum::PeriodPartEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::unfinished_test_entity::UnfinishedTestEntity;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::test_spots_domain_service::TestSpotsDomainService;
use crate::core::domain::weakspot::vocabulary_value_object::VocabularyValueObject;

/// A finished test of the period or of the one before it.
#[derive(Debug)]
pub(crate) struct ChosenTestValueObject {
    pub(crate) test: TestIdValueObject,
    pub(crate) part: PeriodPartEnum,
    pub(crate) typed: UnfinishedTestEntity,
    pub(crate) ending: TestEndingValueObject,
}

impl ChosenTestValueObject {
    /// The milliseconds its results cover.
    pub(crate) fn counted_ms(&self) -> u32 {
        self.ending.counted_ms(self.typed.start().length)
    }

    /// The samples of every spot typed in it.
    pub(crate) fn spots(
        &self,
        vocabulary: &VocabularyValueObject,
    ) -> HashMap<SpotKeyValueObject, SamplesValueObject> {
        TestSpotsDomainService::count(self.typed.start(), self.typed.keys(), vocabulary).spots
    }
}

#[cfg(test)]
#[path = "chosen_test_value_object_test.rs"]
mod chosen_test_value_object_test;
