//! Which spots are weak.

use std::cmp::Reverse;

use super::samples_value_object::SamplesValueObject;
use super::spot_history_value_object::SpotHistoryValueObject;
use super::spot_key_value_object::SpotKeyValueObject;
use super::spot_list_value_object::SpotListValueObject;
use super::weak_spot_value_object::WeakSpotValueObject;

/// A spot is slow from three halves of the average time on.
const SLOW_HALVES: u64 = 3;

/// A spot with all its tests.
type Known<'a> = (&'a SpotKeyValueObject, &'a SpotHistoryValueObject);

/// Finds the weak spots and puts the weakest first.
#[derive(Debug)]
pub(crate) struct WeakSpotPolicy;

impl WeakSpotPolicy {
    /// Over all tests: the spots weak by mistakes.
    pub(crate) fn mistyped(spots: &[Known<'_>]) -> SpotListValueObject {
        let judged = Self::judged(spots);
        SpotListValueObject::from_ranked(!judged.is_empty(), by_mistakes(&judged))
    }

    /// Over all tests: the spots weak by mistakes, then those weak by slowness.
    pub(crate) fn weak(spots: &[Known<'_>]) -> SpotListValueObject {
        let judged = Self::judged(spots);
        let ranked = by_mistakes(&judged).chain(by_slowness(&judged));
        SpotListValueObject::from_ranked(!judged.is_empty(), ranked)
    }

    /// In one test: everything mistyped, the most mistakes first.
    pub(crate) fn of_one_test(
        mut spots: Vec<(&SpotKeyValueObject, SamplesValueObject)>,
    ) -> SpotListValueObject {
        spots.retain(|(_, samples)| samples.mistakes() > 0);
        spots.sort_by(|(key, samples), (other, others)| {
            let most_first = others.mistakes().cmp(&samples.mistakes());
            most_first.then_with(|| key.order(other))
        });
        let ranked = spots
            .into_iter()
            .map(|(key, samples)| WeakSpotValueObject::new(key.clone(), samples, samples));
        SpotListValueObject::from_ranked(true, ranked)
    }

    /// The spots with enough samples.
    pub(super) fn judged<'a>(spots: &[Known<'a>]) -> Vec<Known<'a>> {
        let enough = |(key, history): &Known<'_>| Self::is_judged(key, history);
        spots.iter().copied().filter(enough).collect()
    }

    /// Whether the spot has enough samples.
    pub(crate) fn is_judged(key: &SpotKeyValueObject, history: &SpotHistoryValueObject) -> bool {
        history.all().all() >= key.fewest_samples()
    }

    /// Whether the spot is weak by mistakes.
    pub(crate) fn is_mistyped(key: &SpotKeyValueObject, history: &SpotHistoryValueObject) -> bool {
        Self::is_judged(key, history) && history.is_mistyped(key.fewest_samples())
    }
}

fn is_mistyped((key, history): &Known<'_>) -> bool {
    WeakSpotPolicy::is_mistyped(key, history)
}

fn shown((key, history): Known<'_>) -> WeakSpotValueObject {
    let worse = history.worse(key.fewest_samples());
    WeakSpotValueObject::new(key.clone(), worse, history.all())
}

fn by_mistakes<'a>(judged: &[Known<'a>]) -> impl Iterator<Item = WeakSpotValueObject> + use<'a> {
    let mut mistyped: Vec<Known<'a>> = judged.iter().copied().filter(is_mistyped).collect();
    mistyped.sort_by(|(key, history), (other, others)| {
        let worse = history.worse(key.fewest_samples());
        worse
            .compare_share(others.worse(other.fewest_samples()))
            .then_with(|| key.order(other))
    });
    mistyped.into_iter().map(shown)
}

fn by_slowness<'a>(judged: &[Known<'a>]) -> impl Iterator<Item = WeakSpotValueObject> + use<'a> {
    let mut timed: Vec<(u64, Known<'a>)> = judged
        .iter()
        .filter_map(|&spot| Some((spot.1.all().time_us()?, spot)))
        .collect();
    let sum: u64 = timed.iter().map(|&(time, _)| time).sum();
    let count = u64::try_from(timed.len()).unwrap_or(u64::MAX);
    timed.retain(|(time, spot)| 2 * time * count >= SLOW_HALVES * sum && !is_mistyped(spot));
    timed.sort_by(|(time, (key, _)), (other_time, (other, _))| {
        Reverse(time)
            .cmp(&Reverse(other_time))
            .then_with(|| key.order(other))
    });
    timed.into_iter().map(|(_, spot)| shown(spot))
}

#[cfg(test)]
#[path = "weak_spot_policy_test.rs"]
mod weak_spot_policy_test;
