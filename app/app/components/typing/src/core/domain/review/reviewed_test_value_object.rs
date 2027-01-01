//! A finished test with its review.

use super::test_review_domain_service::TestReviewDomainService;
use super::test_review_value_object::TestReviewValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::statistics::chosen_test_value_object::ChosenTestValueObject;

const SECOND_MS: u32 = 1_000;

/// When a test was typed, how it went and what happened in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReviewedTestValueObject {
    pub(crate) started_at: StartTimeValueObject,
    /// The whole seconds its results cover.
    pub(crate) seconds: u32,
    /// Words per minute in thousandths.
    pub(crate) speed: u32,
    /// Thousandths of a percent.
    pub(crate) accuracy: u32,
    pub(crate) review: TestReviewValueObject,
}

impl ReviewedTestValueObject {
    pub(crate) fn of(test: &ChosenTestValueObject) -> Self {
        let (start, keys) = (test.typed.start(), test.typed.keys());
        let result = test.typed.result(test.ending);
        Self {
            started_at: start.started_at.clone(),
            seconds: test.counted_ms() / SECOND_MS,
            speed: result.speed,
            accuracy: result.accuracy,
            review: TestReviewDomainService::count(start, test.ending, keys),
        }
    }
}

#[cfg(test)]
#[path = "reviewed_test_value_object_test.rs"]
mod reviewed_test_value_object_test;
