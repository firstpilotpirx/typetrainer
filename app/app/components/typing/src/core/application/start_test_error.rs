//! Why a new test cannot be given.

use super::random_error::RandomError;
use crate::core::domain::practice::practice_error::PracticeError;

/// There is no new test.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum StartTestError {
    #[error(transparent)]
    Random(#[from] RandomError),
    #[error(transparent)]
    Practice(#[from] PracticeError),
}

#[cfg(test)]
#[path = "start_test_error_test.rs"]
mod start_test_error_test;
