//! The review of a test.

use super::corrections_value_object::CorrectionsValueObject;
use super::marked_run_value_object::MarkedRunValueObject;
use super::mistake_value_object::MistakeValueObject;

/// The typed text with its marks, the mistakes in the order typed and their numbers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TestReviewValueObject {
    pub(crate) text: Vec<MarkedRunValueObject>,
    pub(crate) mistakes: Vec<MistakeValueObject>,
    pub(crate) corrections: CorrectionsValueObject,
}

#[cfg(test)]
#[path = "test_review_value_object_test.rs"]
mod test_review_value_object_test;
