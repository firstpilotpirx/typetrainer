//! Random numbers.

use super::random_error::RandomError;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// Gives random numbers.
pub trait RandomService: Send + Sync + std::fmt::Debug {
    /// The next random number.
    ///
    /// # Errors
    ///
    /// Fails when the computer has no source of random numbers.
    fn number(&self) -> Result<u64, RandomError>;
}

impl dyn RandomService {
    /// The id of a new test and the order for its words.
    pub(crate) fn new_test(
        &self,
    ) -> Result<(TestIdValueObject, RandomOrderDomainService), RandomError> {
        let (high, low) = (self.number()?, self.number()?);
        Ok((TestIdValueObject::from_numbers(high, low), self.order()?))
    }

    /// A new random order.
    pub(crate) fn order(&self) -> Result<RandomOrderDomainService, RandomError> {
        self.number().map(RandomOrderDomainService::new)
    }
}

#[cfg(test)]
#[path = "random_service_test.rs"]
mod random_service_test;
