//! Why there is no random number.

/// The computer gave no random number.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the computer gave no random number: {reason}")]
pub struct RandomError {
    pub reason: String,
}

#[cfg(test)]
#[path = "random_error_test.rs"]
mod random_error_test;
