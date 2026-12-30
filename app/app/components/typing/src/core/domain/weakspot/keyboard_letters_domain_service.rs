//! The numbers of the letters on the picture of the keyboard.

use super::samples_value_object::SamplesValueObject;
use super::spot_history_value_object::SpotHistoryValueObject;
use super::spot_key_value_object::SpotKeyValueObject;
use super::weak_spot_policy::WeakSpotPolicy;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::statistics::spot_row_value_object::SpotRowValueObject;

/// Gives every letter its numbers, in the order of the alphabet.
#[derive(Debug)]
pub(crate) struct KeyboardLettersDomainService;

impl KeyboardLettersDomainService {
    /// Over all tests: the letters with enough samples, with the share a weak spot shows.
    pub(crate) fn of_all_tests(
        spots: &[(&SpotKeyValueObject, &SpotHistoryValueObject)],
    ) -> Vec<SpotRowValueObject> {
        let judged = WeakSpotPolicy::judged(spots).into_iter();
        rows(judged.map(|(key, history)| (key, history.worse(key.fewest_samples()), history.all())))
    }

    /// In one test: every letter typed in it.
    pub(crate) fn of_one_test<'a>(
        spots: impl IntoIterator<Item = (&'a SpotKeyValueObject, &'a SamplesValueObject)>,
    ) -> Vec<SpotRowValueObject> {
        rows(
            spots
                .into_iter()
                .map(|(key, &samples)| (key, samples, samples)),
        )
    }
}

/// The rows of the letters: the share comes from the first samples, the speed from all of them.
fn rows<'a>(
    spots: impl Iterator<
        Item = (
            &'a SpotKeyValueObject,
            SamplesValueObject,
            SamplesValueObject,
        ),
    >,
) -> Vec<SpotRowValueObject> {
    let mut rows: Vec<SpotRowValueObject> = spots
        .filter(|(key, ..)| key.kind == PracticeKindEnum::Letters)
        .map(|(key, shown, all)| SpotRowValueObject {
            name: key.name.clone(),
            right: shown.right_share(),
            speed: all.speed(),
        })
        .collect();
    rows.sort_by(|row, other| row.name.cmp(&other.name));
    rows
}

#[cfg(test)]
#[path = "keyboard_letters_domain_service_test.rs"]
mod keyboard_letters_domain_service_test;
