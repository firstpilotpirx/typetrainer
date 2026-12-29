//! A test that was typed and has no end yet.

use super::key_event_value_object::KeyEventValueObject;
use super::test_ending_value_object::TestEndingValueObject;
use super::test_length_value_object::TestLengthValueObject;
use super::typing_result_domain_service::TypingResultDomainService;
use super::typing_result_value_object::TypingResultValueObject;

/// The length of a test and its keys so far.
#[derive(Debug)]
pub(crate) struct UnfinishedTestEntity {
    length: TestLengthValueObject,
    keys: Vec<KeyEventValueObject>,
}

impl UnfinishedTestEntity {
    pub(crate) fn new(length: TestLengthValueObject) -> Self {
        Self {
            length,
            keys: Vec::new(),
        }
    }

    /// The number of the last key.
    pub(crate) fn last_seq(&self) -> Option<u32> {
        self.keys.last().map(|key| key.seq)
    }

    /// Adds a key that follows the last one; a key it already has changes nothing.
    pub(crate) fn add(&mut self, key: KeyEventValueObject) {
        if self.last_seq().is_none_or(|last| key.seq > last) {
            self.keys.push(key);
        }
    }

    pub(crate) fn result(&self, ending: TestEndingValueObject) -> TypingResultValueObject {
        TypingResultDomainService::count(self.length, ending, &self.keys)
    }
}

#[cfg(test)]
#[path = "unfinished_test_entity_test.rs"]
mod unfinished_test_entity_test;
