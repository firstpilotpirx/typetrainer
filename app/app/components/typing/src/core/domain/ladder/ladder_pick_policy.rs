//! Which mistakes practice by steps trains, and in which order they take turns.

use std::collections::{HashMap, HashSet};

use super::ladder_choice_enum::LadderChoiceEnum;
use super::ladder_wish_enum::LadderWishEnum;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_error::PracticeError;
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

    /// The mistakes a choice trains, in the order of their turns; there is at least one.
    pub(crate) fn choose(
        catalogue: &PracticeCatalogueValueObject,
        totals: &WeakSpotTotalsValueObject,
        choice: LadderChoiceEnum,
    ) -> Result<Vec<SpotKeyValueObject>, PracticeError> {
        let spots = match choice {
            LadderChoiceEnum::Worst(wish) => worst(totals, wish)?,
            LadderChoiceEnum::Named(spots) => Self::checked(catalogue, spots)?,
        };
        Ok(Self::turns(spots))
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

    /// The named mistakes, when there are any, each once and one the words can train.
    pub(crate) fn checked(
        catalogue: &PracticeCatalogueValueObject,
        spots: Vec<SpotKeyValueObject>,
    ) -> Result<Vec<SpotKeyValueObject>, PracticeError> {
        if spots.is_empty() {
            return Err(PracticeError::NoSpot);
        }
        let mut known = HashSet::new();
        for spot in &spots {
            catalogue.check(spot.kind, &spot.name)?;
            if !known.insert(spot) {
                return Err(PracticeError::SpotTwice {
                    item: spot.name.clone(),
                });
            }
        }
        Ok(spots)
    }
}

fn worst(
    totals: &WeakSpotTotalsValueObject,
    wish: LadderWishEnum,
) -> Result<Vec<SpotKeyValueObject>, PracticeError> {
    let picked = LadderPickPolicy::pick(totals, wish);
    if picked.spots().is_empty() {
        return Err(PracticeError::NoWeakSpot);
    }
    let spots = picked.spots().iter();
    let keys = spots.map(|spot| SpotKeyValueObject::new(spot.kind(), spot.name().to_owned()));
    Ok(keys.collect())
}

#[cfg(test)]
#[path = "ladder_pick_policy_test.rs"]
mod ladder_pick_policy_test;
