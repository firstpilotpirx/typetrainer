//! Which mistakes practice by steps trains, and in which order they take turns.

use std::collections::HashMap;

use super::ladder_wish_enum::LadderWishEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;
use crate::core::domain::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;

/// The kinds trained together.
const COMMON_KINDS: [PracticeKindEnum; 3] = [
    PracticeKindEnum::Letters,
    PracticeKindEnum::Combinations,
    PracticeKindEnum::Words,
];
/// How many mistakes of each kind are trained when they come together.
const OF_EACH_KIND: usize = 2;

/// Picks the worst mistakes.
#[derive(Debug)]
pub(crate) struct LadderPickPolicy;

impl LadderPickPolicy {
    /// The mistakes to train in the order to show: by kind, the worse one first.
    pub(crate) fn pick(
        totals: &WeakSpotTotalsValueObject,
        wish: LadderWishEnum,
    ) -> SpotListValueObject {
        match wish {
            LadderWishEnum::All => SpotListValueObject::joined(
                COMMON_KINDS.map(|kind| totals.mistakes_of(kind)),
                OF_EACH_KIND,
            ),
            LadderWishEnum::Kind(kind) => totals.mistakes_of(kind),
        }
    }

    /// The mistakes in the order of their turns: the first of every kind, then the second ones.
    pub(crate) fn turns(spots: Vec<SpotKeyValueObject>) -> Vec<SpotKeyValueObject> {
        let mut before: HashMap<PracticeKindEnum, usize> = HashMap::new();
        let mut placed: Vec<(usize, SpotKeyValueObject)> = Vec::with_capacity(spots.len());
        for spot in spots {
            let place = before.entry(spot.kind).or_default();
            placed.push((*place, spot));
            *place += 1;
        }
        placed.sort_by_key(|&(place, _)| place);
        placed.into_iter().map(|(_, spot)| spot).collect()
    }
}

#[cfg(test)]
#[path = "ladder_pick_policy_test.rs"]
mod ladder_pick_policy_test;
