//! When a test began.

use jiff::{Timestamp, civil::Date};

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

    /// The day the user saw on the calendar.
    pub(crate) fn day(&self) -> Date {
        self.0
            .trim_end_matches(['Z', 'z'])
            .parse()
            .unwrap_or_default()
    }

    /// The moment itself, the same in every time zone.
    pub(crate) fn instant(&self) -> Timestamp {
        self.0.parse().unwrap_or_default()
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "start_time_value_object_test.rs"]
mod start_time_value_object_test;
