//! What mistakes and their corrections cost.

use crate::core::domain::figure_domain_service::FigureDomainService;

/// The numbers of correction of a test or of the tests of a period.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CorrectionsValueObject {
    pub(crate) mistakes: u32,
    pub(crate) corrected: u32,
    /// The erased letters, also those no mistake caused.
    pub(crate) erased: u32,
    /// The time the corrections took.
    pub(crate) time_ms: u64,
    /// The time the results cover.
    pub(crate) counted_ms: u64,
}

impl CorrectionsValueObject {
    /// The mistakes left wrong.
    pub(crate) fn left(self) -> u32 {
        self.mistakes.saturating_sub(self.corrected)
    }

    pub(crate) fn add(&mut self, other: Self) {
        self.mistakes += other.mistakes;
        self.corrected += other.corrected;
        self.erased += other.erased;
        self.time_ms += other.time_ms;
        self.counted_ms += other.counted_ms;
    }

    /// The share of the counted time the corrections took, in thousandths of a percent.
    pub(crate) fn share(self) -> u32 {
        FigureDomainService::share(self.time_ms, self.counted_ms).unwrap_or(0)
    }
}

#[cfg(test)]
#[path = "corrections_value_object_test.rs"]
mod corrections_value_object_test;
