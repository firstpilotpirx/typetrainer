//! Random numbers of the operating system.

use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;

/// Asks the operating system for each number.
#[derive(Debug)]
pub(crate) struct OsRandomService;

impl RandomService for OsRandomService {
    fn number(&self) -> Result<u64, RandomError> {
        getrandom::u64().map_err(|error| RandomError {
            reason: error.to_string(),
        })
    }
}

#[cfg(test)]
#[path = "os_random_service_test.rs"]
mod os_random_service_test;
