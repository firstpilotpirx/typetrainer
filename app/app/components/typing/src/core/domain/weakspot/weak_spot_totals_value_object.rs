//! The weak spots over all tests.

use std::collections::HashMap;

use super::keyboard_letters_domain_service::KeyboardLettersDomainService;
use super::mixed_up_pair_value_object::MixedUpPairValueObject;
use super::spot_history_value_object::SpotHistoryValueObject;
use super::spot_key_value_object::SpotKeyValueObject;
use super::spot_list_value_object::SpotListValueObject;
use super::test_spots_domain_service::TestSpotsDomainService;
use super::vocabulary_value_object::VocabularyValueObject;
use super::weak_spot_policy::WeakSpotPolicy;
use super::weak_spot_report_value_object::WeakSpotReportValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// How often a pair of letters is mixed up before it is shown.
const FEWEST_TIMES: u32 = 2;

/// The sums of every finished test, for the words of one word list.
#[derive(Debug, Default)]
pub(crate) struct WeakSpotTotalsValueObject {
    vocabulary: VocabularyValueObject,
    spots: HashMap<SpotKeyValueObject, SpotHistoryValueObject>,
    mixed_up: HashMap<(char, char), u32>,
}

impl WeakSpotTotalsValueObject {
    pub(crate) fn new(list: &WordListValueObject) -> Self {
        Self {
            vocabulary: VocabularyValueObject::from_list(list),
            ..Self::default()
        }
    }

    /// Takes in a finished test.
    pub(crate) fn add(&mut self, start: &TestStartValueObject, keys: &[KeyEventValueObject]) {
        let test = TestSpotsDomainService::count(start, keys, &self.vocabulary);
        let day = start.started_at.day();
        for (key, samples) in test.spots {
            self.spots.entry(key).or_default().add(day, samples);
        }
        for (pair, times) in test.mixed_up {
            *self.mixed_up.entry(pair).or_default() += times;
        }
    }

    /// The report over all tests.
    pub(crate) fn report(&self) -> WeakSpotReportValueObject {
        WeakSpotReportValueObject::new(
            |kinds| WeakSpotPolicy::weak(&self.of(|key| kinds.contains(&key.kind))),
            MixedUpPairValueObject::most_frequent(&self.mixed_up, FEWEST_TIMES),
            KeyboardLettersDomainService::of_all_tests(&self.of(|_| true)),
        )
    }

    /// The report of one finished test.
    pub(crate) fn report_of(
        &self,
        start: &TestStartValueObject,
        keys: &[KeyEventValueObject],
    ) -> WeakSpotReportValueObject {
        let test = TestSpotsDomainService::count(start, keys, &self.vocabulary);
        WeakSpotReportValueObject::new(
            |kinds| {
                let spots = test.spots.iter();
                let of_kinds = spots.filter(|(key, _)| kinds.contains(&key.kind));
                WeakSpotPolicy::of_one_test(of_kinds.map(|(key, &sum)| (key, sum)).collect())
            },
            MixedUpPairValueObject::most_frequent(&test.mixed_up, 1),
            KeyboardLettersDomainService::of_one_test(
                test.spots.iter().map(|(key, &sum)| (key, sum)),
            ),
        )
    }

    /// The worst mistakes of a group of practice; a letter no word holds cannot be practised.
    pub(crate) fn mistakes(&self, group: &PracticeGroupValueObject) -> SpotListValueObject {
        WeakSpotPolicy::mistyped(&self.of(|key| self.trains(group, key)))
    }

    /// Whether practice of the group can train the spot.
    fn trains(&self, group: &PracticeGroupValueObject, key: &SpotKeyValueObject) -> bool {
        let has_word =
            key.kind != PracticeKindEnum::Letters || self.vocabulary.has_letter(&key.name);
        has_word && key.kind == group.kind() && group.takes(&key.name)
    }

    fn of(
        &self,
        wanted: impl Fn(&SpotKeyValueObject) -> bool,
    ) -> Vec<(&SpotKeyValueObject, &SpotHistoryValueObject)> {
        self.spots.iter().filter(|(key, _)| wanted(key)).collect()
    }
}

#[cfg(test)]
#[path = "weak_spot_totals_value_object_test.rs"]
mod weak_spot_totals_value_object_test;
