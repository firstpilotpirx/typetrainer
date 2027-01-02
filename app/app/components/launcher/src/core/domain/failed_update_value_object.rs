//! An update that did not work.

use jiff::Timestamp;

/// The version that did not start, when and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedUpdateValueObject {
    pub version: String,
    pub time: Timestamp,
    /// The last lines the version wrote.
    pub reason: Vec<String>,
}

#[cfg(test)]
#[path = "failed_update_value_object_test.rs"]
mod failed_update_value_object_test;
