//! Random order from one random number.

const STEP: u64 = 0x9e37_79b9_7f4a_7c15;
const FIRST_FACTOR: u64 = 0xbf58_476d_1ce4_e5b9;
const SECOND_FACTOR: u64 = 0x94d0_49bb_1331_11eb;
const FIRST_SHIFT: u32 = 30;
const SECOND_SHIFT: u32 = 27;
const THIRD_SHIFT: u32 = 31;

/// Puts words into a random order; the same first number always gives the same orders
/// (the `SplitMix64` generator).
#[derive(Debug)]
pub(crate) struct RandomOrderDomainService {
    state: u64,
}

impl RandomOrderDomainService {
    pub(crate) fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub(crate) fn shuffle(&mut self, words: &mut [String]) {
        words.sort_by_cached_key(|_| self.next_number());
    }

    /// One of the items; nothing when there are none.
    pub(crate) fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        items.iter().min_by_key(|_| self.next_number())
    }

    fn next_number(&mut self) -> u64 {
        self.state = self.state.wrapping_add(STEP);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> FIRST_SHIFT)).wrapping_mul(FIRST_FACTOR);
        mixed = (mixed ^ (mixed >> SECOND_SHIFT)).wrapping_mul(SECOND_FACTOR);
        mixed ^ (mixed >> THIRD_SHIFT)
    }
}

#[cfg(test)]
#[path = "random_order_domain_service_test.rs"]
mod random_order_domain_service_test;
