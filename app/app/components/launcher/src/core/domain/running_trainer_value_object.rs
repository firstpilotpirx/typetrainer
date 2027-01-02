//! What a running trainer tells about itself.

/// The trainer that answers at a port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningTrainerValueObject {
    /// Its version.
    pub version: String,
    /// Whether someone is typing a test in it.
    pub typing: bool,
}

impl RunningTrainerValueObject {
    /// Whether this is the version that was started.
    pub(crate) fn is_of(&self, version: &str) -> bool {
        self.version == version
    }
}

#[cfg(test)]
#[path = "running_trainer_value_object_test.rs"]
mod running_trainer_value_object_test;
