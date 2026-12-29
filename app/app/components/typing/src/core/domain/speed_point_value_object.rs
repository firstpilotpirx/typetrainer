//! The speed at one moment of a test.

/// The speed of the last seconds before a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SpeedPointValueObject {
    /// Whole seconds since the first letter.
    pub(crate) second: u32,
    /// Thousandths of a word per minute.
    pub(crate) speed: u32,
}

#[cfg(test)]
#[path = "speed_point_value_object_test.rs"]
mod speed_point_value_object_test;
