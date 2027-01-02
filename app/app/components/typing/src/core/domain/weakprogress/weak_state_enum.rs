//! How a weak spot goes.

/// Half a percent in thousandths; from it on a share rounds up.
const HALF_PERCENT: u32 = 500;
const PERCENT: u32 = 1_000;

/// Learned, new, or how the share of right ones changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WeakStateEnum {
    Learned,
    Better,
    Worse,
    Same,
    New,
}

impl WeakStateEnum {
    /// Compares two shares in thousandths of a percent as they are shown, in whole percent.
    pub(crate) fn of_change(then: u32, now: u32) -> Self {
        let shown = |share: u32| (share + HALF_PERCENT) / PERCENT;
        match shown(now).cmp(&shown(then)) {
            std::cmp::Ordering::Less => Self::Worse,
            std::cmp::Ordering::Equal => Self::Same,
            std::cmp::Ordering::Greater => Self::Better,
        }
    }
}

#[cfg(test)]
#[path = "weak_state_enum_test.rs"]
mod weak_state_enum_test;
