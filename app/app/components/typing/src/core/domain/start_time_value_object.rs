//! When a test began.

use jiff::Timestamp;

/// The date and time of the first letter, with the offset of the user's time zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartTimeValueObject(String);

impl StartTimeValueObject {
    /// The time of a text such as `2026-01-31T09:30:00+01:00`; the offset is needed.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        let time = text.parse::<Timestamp>();
        time.is_ok().then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "start_time_value_object_test.rs"]
mod start_time_value_object_test;
