//! How the permanent run is.

use super::failed_update_value_object::FailedUpdateValueObject;

/// What the user learns about the permanent run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PermanentRunStateEnum {
    /// Nothing runs by itself.
    Off,
    /// The trainer answers.
    On {
        version: String,
        port: u16,
        failed_update: Option<FailedUpdateValueObject>,
    },
    /// The trainer should run, but does not answer.
    Silent {
        port: u16,
        last_lines: Vec<String>,
        failed_update: Option<FailedUpdateValueObject>,
    },
}

#[cfg(test)]
#[path = "permanent_run_state_enum_test.rs"]
mod permanent_run_state_enum_test;
