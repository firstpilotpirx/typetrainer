//! What a list of weak spots says.

/// Whether there are weak spots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpotListStateEnum {
    Found,
    /// There are enough samples and no weak spot.
    NoSpot,
    /// Nothing has enough samples yet.
    TooFew,
}

#[cfg(test)]
#[path = "spot_list_state_enum_test.rs"]
mod spot_list_state_enum_test;
