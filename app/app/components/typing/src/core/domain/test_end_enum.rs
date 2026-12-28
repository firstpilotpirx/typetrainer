//! Why a test ended.

/// The time was over, or the user stopped the test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestEndEnum {
    Time,
    Stopped,
}

#[cfg(test)]
#[path = "test_end_enum_test.rs"]
mod test_end_enum_test;
