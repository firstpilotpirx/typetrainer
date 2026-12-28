//! The name of one test.

/// A unique id of a test, made of random numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestIdValueObject(String);

impl TestIdValueObject {
    pub(crate) fn from_numbers(high: u64, low: u64) -> Self {
        Self(format!("{high:016x}{low:016x}"))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "test_id_value_object_test.rs"]
mod test_id_value_object_test;
