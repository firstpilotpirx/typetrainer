//! Keys that came together.

use super::key_event_value_object::KeyEventValueObject;

/// Keys of one test in the order typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeyBatchValueObject(Vec<KeyEventValueObject>);

impl KeyBatchValueObject {
    /// The batch, when the number of every key is above the one before it.
    pub(crate) fn from_keys(keys: Vec<KeyEventValueObject>) -> Option<Self> {
        keys.is_sorted_by(|one, next| one.seq < next.seq)
            .then_some(Self(keys))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The keys that follow the key of that number; all of them without one.
    pub(crate) fn after(self, last: Option<u32>) -> impl Iterator<Item = KeyEventValueObject> {
        self.0
            .into_iter()
            .filter(move |key| last.is_none_or(|last| key.seq > last))
    }
}

#[cfg(test)]
#[path = "key_batch_value_object_test.rs"]
mod key_batch_value_object_test;
