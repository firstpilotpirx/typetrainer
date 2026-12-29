//! A test that was typed and has no end yet.

use super::key_event_value_object::KeyEventValueObject;
use super::test_ending_value_object::TestEndingValueObject;
use super::test_start_value_object::TestStartValueObject;
use super::typing_result_domain_service::TypingResultDomainService;
use super::typing_result_value_object::TypingResultValueObject;

/// The start of a test and its keys so far.
#[derive(Debug)]
pub(crate) struct UnfinishedTestEntity {
    start: TestStartValueObject,
    keys: Vec<KeyEventValueObject>,
}

impl UnfinishedTestEntity {
    pub(crate) fn new(start: TestStartValueObject) -> Self {
        Self {
            start,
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

    pub(crate) fn start(&self) -> &TestStartValueObject {
        &self.start
    }

    pub(crate) fn keys(&self) -> &[KeyEventValueObject] {
        &self.keys
    }

    pub(crate) fn result(&self, ending: TestEndingValueObject) -> TypingResultValueObject {
        TypingResultDomainService::count(self.start.length, ending, &self.keys)
    }
}

#[cfg(test)]
#[path = "unfinished_test_entity_test.rs"]
mod unfinished_test_entity_test;
