//! Random numbers.

use super::random_error::RandomError;

/// Gives random numbers.
pub trait RandomService: Send + Sync + std::fmt::Debug {
    /// The next random number.
    ///
    /// # Errors
    ///
    /// Fails when the computer has no source of random numbers.
    fn number(&self) -> Result<u64, RandomError>;
}
