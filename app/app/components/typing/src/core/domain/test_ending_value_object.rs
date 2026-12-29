//! How a typed test ended.

use super::test_end_enum::TestEndEnum;
use super::test_length_value_object::TestLengthValueObject;

/// The end of a test and the time since its first letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestEndingValueObject {
    pub ended: TestEndEnum,
    pub elapsed_ms: u32,
}

impl TestEndingValueObject {
    /// The milliseconds the results cover, for a test of that length.
    pub(crate) fn counted_ms(self, length: TestLengthValueObject) -> u32 {
        match self.ended {
            TestEndEnum::Time => length.milliseconds(),
            TestEndEnum::Stopped => self.elapsed_ms.min(length.milliseconds()),
        }
    }
}

#[cfg(test)]
#[path = "test_ending_value_object_test.rs"]
mod test_ending_value_object_test;
