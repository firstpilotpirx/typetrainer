//! The weak spots of one kind or group.

use super::spot_list_state_enum::SpotListStateEnum;
use super::weak_spot_value_object::WeakSpotValueObject;

/// How many weak spots are shown together.
const SHOWN: usize = 3;

/// Up to 3 weak spots, the weakest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpotListValueObject {
    spots: Vec<WeakSpotValueObject>,
    judged: bool,
}

impl SpotListValueObject {
    /// The first of the ranked spots, without a combination that holds or is part of one before
    /// it. `judged` says whether anything had enough samples.
    pub(crate) fn from_ranked(
        judged: bool,
        ranked: impl IntoIterator<Item = WeakSpotValueObject>,
    ) -> Self {
        let mut spots: Vec<WeakSpotValueObject> = Vec::new();
        for spot in ranked {
            if spots.len() == SHOWN {
                break;
            }
            if !spots.iter().any(|before| before.doubles(&spot)) {
                spots.push(spot);
            }
        }
        Self { spots, judged }
    }

    /// The lists one after another, no more than so many spots of each.
    pub(crate) fn joined(lists: impl IntoIterator<Item = Self>, of_each: usize) -> Self {
        let mut all = Self {
            spots: Vec::new(),
            judged: false,
        };
        for list in lists {
            all.judged |= list.judged;
            all.spots.extend(list.spots.into_iter().take(of_each));
        }
        all
    }

    pub(crate) fn state(&self) -> SpotListStateEnum {
        match (self.spots.is_empty(), self.judged) {
            (false, _) => SpotListStateEnum::Found,
            (true, true) => SpotListStateEnum::NoSpot,
            (true, false) => SpotListStateEnum::TooFew,
        }
    }

    pub(crate) fn spots(&self) -> &[WeakSpotValueObject] {
        &self.spots
    }
}

#[cfg(test)]
#[path = "spot_list_value_object_test.rs"]
mod spot_list_value_object_test;
