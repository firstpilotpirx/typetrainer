//! The name of one test.

const DIGITS: usize = 32;

/// A unique id of a test, 32 hexadecimal digits made of random numbers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TestIdValueObject(String);

impl TestIdValueObject {
    #[must_use]
    pub fn from_numbers(high: u64, low: u64) -> Self {
        Self(format!("{high:016x}{low:016x}"))
    }

    /// The id written as that text, when it is one.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        let digits = text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        (text.len() == DIGITS && digits).then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "test_id_value_object_test.rs"]
mod test_id_value_object_test;
