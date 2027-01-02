//! The weak spots over all tests.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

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
            KeyboardLettersDomainService::of_all_tests(&self.spots.iter().collect::<Vec<_>>()),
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
            KeyboardLettersDomainService::of_one_test(&test.spots),
        )
    }

    /// The worst mistakes of a group of practice; a letter no word holds cannot be practised.
    pub(crate) fn mistakes(&self, group: &PracticeGroupValueObject) -> SpotListValueObject {
        WeakSpotPolicy::mistyped(&self.of(|key| self.trains(group, key)))
    }

    /// The worst mistakes of a kind, whatever their group.
    pub(crate) fn mistakes_of(&self, kind: PracticeKindEnum) -> SpotListValueObject {
        WeakSpotPolicy::mistyped(&self.of(|key| key.kind == kind && self.has_word(key)))
    }

    /// Whether a spot is weak by mistakes now.
    pub(crate) fn is_mistyped(&self, key: &SpotKeyValueObject) -> bool {
        let history = self.spots.get(key);
        history.is_some_and(|history| WeakSpotPolicy::is_mistyped(key, history))
    }

    /// The letters, digits or symbols that were typed for this one or the other way round, the
    /// most frequent first.
    pub(crate) fn mixed_up_with(&self, letter: char) -> Vec<char> {
        let mut others: BTreeMap<char, u32> = BTreeMap::new();
        for (&(expected, typed), times) in &self.mixed_up {
            let pair = [expected, typed].map(|held| held.to_lowercase().next().unwrap_or(held));
            match pair {
                [one, other] | [other, one] if one == letter && other != letter => {
                    *others.entry(other).or_default() += times;
                }
                _ => {}
            }
        }
        let mut ranked: Vec<(char, u32)> = others.into_iter().collect();
        ranked.sort_by_key(|&(_, times)| Reverse(times));
        ranked.into_iter().map(|(other, _)| other).collect()
    }

    /// Whether practice of the group can train the spot.
    fn trains(&self, group: &PracticeGroupValueObject, key: &SpotKeyValueObject) -> bool {
        key.kind == group.kind() && group.takes(&key.name) && self.has_word(key)
    }

    /// Whether a letter is in a word; every other spot is.
    fn has_word(&self, key: &SpotKeyValueObject) -> bool {
        key.kind != PracticeKindEnum::Letters || self.vocabulary.has_letter(&key.name)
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
